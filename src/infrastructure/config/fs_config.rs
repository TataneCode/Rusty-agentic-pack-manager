use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::application::config::dto::AppConfigDto;
use crate::application::config::traits::ConfigRepository;
use crate::application::error::ApplicationError;
use crate::domain::config::value_objects::LibraryPath;

/// Raw config file shape. Every key is optional.
#[derive(Debug, Default, Deserialize)]
struct RawConfig {
    #[serde(default)]
    packs_dir: Option<String>,
    #[serde(default)]
    default_cli: Option<String>,
}

/// Reads the user configuration file (`config.toml`). Read-only: the file
/// is edited by hand, never written by the application. A missing file is
/// an empty config; a malformed file, an empty `packs_dir` or a `~` path is
/// an `InvalidConfig` naming the file. A relative `packs_dir` is resolved
/// against the directory of the running executable.
pub struct FsConfigRepository {
    path: PathBuf,
}

impl FsConfigRepository {
    pub fn new(path: PathBuf) -> FsConfigRepository {
        FsConfigRepository { path }
    }

    /// The default config file location from the environment:
    /// `$XDG_CONFIG_HOME/rapm/config.toml`, else `$HOME/.config/rapm/config.toml`,
    /// else `%APPDATA%\rapm\config.toml` on Windows.
    pub fn discover() -> Option<FsConfigRepository> {
        let path = config_file_path(
            std::env::var_os("XDG_CONFIG_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
            std::env::var_os("APPDATA").as_deref(),
        )?;
        Some(FsConfigRepository::new(path))
    }

    fn invalid_config(&self, message: impl Into<String>) -> ApplicationError {
        ApplicationError::InvalidConfig {
            path: self.path.to_string_lossy().into_owned(),
            message: message.into(),
        }
    }
}

#[cfg_attr(not(windows), allow(unused_variables))]
fn config_file_path(
    xdg_config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
    appdata: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    if let Some(xdg) = xdg_config_home {
        if !xdg.is_empty() {
            return Some(std::path::Path::new(xdg).join("rapm").join("config.toml"));
        }
    }
    #[cfg(windows)]
    if let Some(appdata) = appdata {
        if !appdata.is_empty() {
            return Some(
                std::path::Path::new(appdata)
                    .join("rapm")
                    .join("config.toml"),
            );
        }
    }
    let home = home?;
    if home.is_empty() {
        return None;
    }
    Some(
        std::path::Path::new(home)
            .join(".config")
            .join("rapm")
            .join("config.toml"),
    )
}

impl FsConfigRepository {
    /// Directory of the running executable, used to resolve a relative
    /// `packs_dir` (e.g. `packs_dir = "packs"` with rapm in `/bin/tools/`
    /// means `/bin/tools/packs`).
    fn current_exe_dir() -> Option<PathBuf> {
        std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
    }

    /// Load with an explicit executable directory; `load()` uses the real
    /// one. Pure resolution rule, kept separate for env-independent tests.
    fn load_with_exe_dir(&self, exe_dir: Option<&Path>) -> Result<AppConfigDto, ApplicationError> {
        if !self.path.is_file() {
            return Ok(AppConfigDto::default());
        }
        let raw = std::fs::read_to_string(&self.path).map_err(|source| ApplicationError::Io {
            path: self.path.to_string_lossy().into_owned(),
            source,
        })?;
        let parsed: RawConfig =
            toml::from_str(&raw).map_err(|err| self.invalid_config(err.to_string()))?;
        let packs_dir = match parsed.packs_dir {
            None => None,
            Some(raw_dir) => {
                let path = LibraryPath::new(PathBuf::from(&raw_dir))
                    .map_err(|err| self.invalid_config(err.to_string()))?
                    .into_path_buf();
                Some(if path.is_absolute() {
                    path
                } else {
                    let exe_dir = exe_dir.ok_or_else(|| {
                        self.invalid_config(
                            "relative packs_dir but the executable path is unavailable",
                        )
                    })?;
                    exe_dir.join(&path)
                })
            }
        };
        Ok(AppConfigDto {
            packs_dir,
            default_cli: parsed.default_cli,
        })
    }
}

impl ConfigRepository for FsConfigRepository {
    fn load(&self) -> Result<AppConfigDto, ApplicationError> {
        let exe_dir = Self::current_exe_dir();
        self.load_with_exe_dir(exe_dir.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn repo_at(tmp: &TempDir) -> FsConfigRepository {
        FsConfigRepository::new(tmp.path().join("config.toml"))
    }

    #[test]
    fn missing_file_is_an_empty_config_not_an_error() {
        let tmp = TempDir::new().unwrap();
        let dto = repo_at(&tmp).load().unwrap();
        assert_eq!(dto, AppConfigDto::default());
    }

    #[test]
    fn valid_config_loads_both_keys() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("config.toml"),
            r#"
packs_dir = "/home/u/my-packs"
default_cli = "gemini"
"#,
        )
        .unwrap();
        let dto = repo_at(&tmp).load().unwrap();
        assert_eq!(dto.packs_dir, Some(PathBuf::from("/home/u/my-packs")));
        assert_eq!(dto.default_cli.as_deref(), Some("gemini"));
    }

    #[test]
    fn partial_config_loads_with_the_other_key_absent() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("config.toml"), "default_cli = \"vibe\"\n").unwrap();
        let dto = repo_at(&tmp).load().unwrap();
        assert_eq!(dto.packs_dir, None);
        assert_eq!(dto.default_cli.as_deref(), Some("vibe"));
    }

    #[test]
    fn malformed_toml_is_an_invalid_config_naming_the_file() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("config.toml"), "not = [toml").unwrap();
        let err = repo_at(&tmp).load().unwrap_err();
        match err {
            ApplicationError::InvalidConfig { path, message } => {
                assert!(path.ends_with("config.toml"));
                assert!(!message.is_empty());
            }
            other => panic!("expected InvalidConfig, got {other:?}"),
        }
    }

    #[test]
    fn relative_packs_dir_is_resolved_against_the_executable_dir() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("config.toml"),
            "packs_dir = \"packs\"\n",
        )
        .unwrap();
        let dto = repo_at(&tmp)
            .load_with_exe_dir(Some(Path::new("/bin/tools")))
            .unwrap();
        assert_eq!(dto.packs_dir, Some(PathBuf::from("/bin/tools/packs")));
    }

    #[test]
    fn relative_packs_dir_without_an_executable_dir_is_an_error() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("config.toml"),
            "packs_dir = \"packs\"\n",
        )
        .unwrap();
        let err = repo_at(&tmp).load_with_exe_dir(None).unwrap_err();
        assert!(matches!(err, ApplicationError::InvalidConfig { .. }));
    }

    #[test]
    fn tilde_packs_dir_is_rejected() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("config.toml"), "packs_dir = \"~/packs\"\n").unwrap();
        let err = repo_at(&tmp)
            .load_with_exe_dir(Some(Path::new("/bin/tools")))
            .unwrap_err();
        assert!(matches!(err, ApplicationError::InvalidConfig { .. }));
    }

    #[test]
    fn config_file_path_priority_matrix() {
        let p = config_file_path(
            Some(std::ffi::OsStr::new("/xdg-cfg")),
            Some(std::ffi::OsStr::new("/home/u")),
            Some(std::ffi::OsStr::new("C:/appdata")),
        )
        .unwrap();
        assert_eq!(p, PathBuf::from("/xdg-cfg/rapm/config.toml"));
        let p = config_file_path(
            Some(std::ffi::OsStr::new("")),
            Some(std::ffi::OsStr::new("/home/u")),
            None,
        )
        .unwrap();
        assert_eq!(p, PathBuf::from("/home/u/.config/rapm/config.toml"));
        assert!(config_file_path(None, None, None).is_none());
        assert!(config_file_path(None, Some(std::ffi::OsStr::new("")), None).is_none());
    }
}
