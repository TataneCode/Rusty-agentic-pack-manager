//! Composition root (E19 #6): the single place where application services
//! are wired to infrastructure adapters. `main.rs` and the integration
//! tests both call these factories, so a wiring change cannot silently
//! diverge between the binary and the test suites (the E17 CI break came
//! from a hand-wired IT meeting a changed constructor).
//!
//! `anyhow` is used here, at the composition edge, exactly like in
//! `main.rs` (rules/quality.md reserves it for that edge).

use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::application::cli_profile::service::CliProfileService;
use crate::application::cli_profile::traits::CliProfileRepository;
use crate::application::config::dto::AppConfigDto;
use crate::application::config::service::ConfigService;
use crate::application::explorer::service::ExplorerService;
use crate::application::library::traits::LibraryInitializer;
use crate::application::pack::service::PackService;
use crate::application::pack_admin::service::PackAdminService;
use crate::application::pack_view::service::PackViewService;
use crate::infrastructure::cli_profile::loader::FsCliProfileRepository;
use crate::infrastructure::config::fs_config::FsConfigRepository;
use crate::infrastructure::filesystem::explorer::{FsExplorer, FsInstallDestination};
use crate::infrastructure::filesystem::library::{FsLibraryInitializer, PackLibrary};
use crate::infrastructure::pack::content::FsPackContentRepository;
use crate::infrastructure::pack::index::FsInstallIndexRepository;
use crate::infrastructure::pack::loader::FsPackRepository;
use crate::infrastructure::pack::scan::FsBaseDirScanner;
use crate::infrastructure::pack::writer::FsPackWriter;
use crate::presentation::tui::app::App;

/// Load the user configuration file (E12). No config file (or no config
/// directory in the environment) means an empty config.
pub fn load_config() -> Result<AppConfigDto> {
    match FsConfigRepository::discover() {
        Some(repository) => Ok(ConfigService::new(Box::new(repository)).load()?),
        None => Ok(AppConfigDto::default()),
    }
}

/// A configured `default_cli` must name a loaded CLI profile (E12).
pub fn validate_config(library: &PackLibrary, config: &AppConfigDto) -> Result<()> {
    let profiles = FsCliProfileRepository::new(library.profile_roots.clone());
    let registry = profiles.registry().context("CLI profiles unreadable")?;
    if let Some(cli) = &config.default_cli {
        registry
            .validate(cli)
            .with_context(|| format!("invalid default_cli in the config file: {cli}"))?;
    }
    Ok(())
}

/// Build the TUI `App` on `start_dir`, wired exactly like the binary.
pub fn build_app(
    start_dir: PathBuf,
    library: &PackLibrary,
    default_cli: Option<String>,
) -> Result<App> {
    let content =
        FsPackContentRepository::new(library.roots.clone()).context("pack content repo")?;
    let pack_service = build_pack_service(library, default_cli)?;
    let explorer = ExplorerService::new(Box::new(FsExplorer));
    let view_service = PackViewService::new(Box::new(content));
    Ok(App::new(pack_service, explorer, view_service, start_dir))
}

/// Create the user library root so the TUI also starts on a fresh machine
/// (idempotent create_dir_all via the LibraryInitializer port).
pub fn ensure_user_root(library: &PackLibrary) -> Result<()> {
    FsLibraryInitializer
        .ensure_user_root(&library.user_root)
        .with_context(|| {
            format!(
                "cannot create user pack library: {}",
                library.user_root.display()
            )
        })
}

/// The `PackAdminService` behind `rapm add` / `rapm remove` (E13): packs
/// are written to (and removed from) the writable root of the library.
/// Built only for those commands: read-only CLI commands must not create
/// the user library directory as a side effect (the writer creates the
/// root itself on `add`; repositories tolerate a missing root).
pub fn build_admin_service(library: &PackLibrary) -> Result<PackAdminService> {
    let profiles = FsCliProfileRepository::new(library.profile_roots.clone());
    let registry = profiles.registry().context("CLI profiles unreadable")?;
    let repository = FsPackRepository::with_profiles(library.roots.clone(), registry.clone())
        .with_context(|| format!("pack library unreadable: {:?}", library.roots))?;
    let writer = FsPackWriter::new(library.user_root.clone());
    Ok(PackAdminService::new(
        Box::new(repository),
        Box::new(writer),
        Box::new(FsBaseDirScanner),
    )
    .with_profiles(registry))
}

/// The `PackService` used by both the TUI and the headless CLI (E03):
/// same adapters, same profile resolver. `default_cli` is the configured
/// default target CLI (E12).
pub fn build_pack_service(
    library: &PackLibrary,
    default_cli: Option<String>,
) -> Result<PackService> {
    let profiles = FsCliProfileRepository::new(library.profile_roots.clone());
    let registry = profiles.registry().context("CLI profiles unreadable")?;
    let pack_repository = FsPackRepository::with_profiles(library.roots.clone(), registry)
        .with_context(|| format!("pack library unreadable: {:?}", library.roots))?;
    let destination = FsInstallDestination::new(library.roots.clone());
    let content =
        FsPackContentRepository::new(library.roots.clone()).context("pack content repo")?;
    Ok(PackService::new(
        Box::new(pack_repository),
        Box::new(destination),
        Box::new(FsInstallIndexRepository),
        CliProfileService::new(Box::new(profiles), Box::new(content)),
        default_cli,
    ))
}
