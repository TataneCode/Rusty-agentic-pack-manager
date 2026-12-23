use std::fmt;

use crate::domain::pack::installed::INDEX_FILENAME;

#[derive(Debug, PartialEq, Eq)]
pub enum DomainError {
    EmptyName,
    InvalidName(String),
    InvalidVersion(String),
    EmptyCliList,
    UnknownCli(String),
    InvalidCliId(String),
    UnknownCliProfile(String),
    MissingProfileTemplate(String),
    InvalidProfileTemplate(String),
    UnknownItemKind(String),
    EmptyItemSource,
    EmptyItemDestination,
    ItemDestinationOutsideTarget(String),
    InstallCollision(String),
    ReservedDestination(String),
    EmptyInstallPaths,
    InstallPathOutsideTarget(String),
    DuplicateItemSource(String),
    InvalidLibraryPath(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::EmptyName => write!(f, "pack name must not be empty"),
            DomainError::InvalidName(n) => write!(f, "invalid pack name: {n}"),
            DomainError::InvalidVersion(v) => write!(f, "invalid pack version: {v}"),
            DomainError::EmptyCliList => write!(f, "pack must target at least one CLI"),
            DomainError::UnknownCli(c) => write!(f, "unknown target CLI: {c}"),
            DomainError::InvalidCliId(c) => write!(f, "invalid CLI id: {c}"),
            DomainError::UnknownCliProfile(c) => {
                write!(f, "no CLI profile loaded for: {c}")
            }
            DomainError::MissingProfileTemplate(t) => {
                write!(f, "CLI profile is missing the destination template: {t}")
            }
            DomainError::InvalidProfileTemplate(t) => {
                write!(f, "invalid destination template in CLI profile: {t}")
            }
            DomainError::UnknownItemKind(k) => write!(f, "unknown pack item kind: {k}"),
            DomainError::EmptyItemSource => write!(f, "pack item source must not be empty"),
            DomainError::EmptyItemDestination => {
                write!(f, "pack item destination must not be empty")
            }
            DomainError::ItemDestinationOutsideTarget(d) => {
                write!(f, "pack item destination escapes target root: {d}")
            }
            DomainError::InstallCollision(d) => {
                write!(f, "installation collision on destination: {d}")
            }
            DomainError::ReservedDestination(d) => {
                write!(f, "reserved destination ({INDEX_FILENAME}): {d}")
            }
            DomainError::EmptyInstallPaths => {
                write!(f, "an installed pack must record at least one path")
            }
            DomainError::InstallPathOutsideTarget(p) => {
                write!(f, "installed path escapes target root: {p}")
            }
            DomainError::DuplicateItemSource(s) => {
                write!(f, "duplicate pack item source: {s}")
            }
            DomainError::InvalidLibraryPath(p) => {
                write!(
                    f,
                    "invalid library path (non-empty, leading '~' not allowed): {p}"
                )
            }
        }
    }
}

impl std::error::Error for DomainError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_messages_carry_the_offending_value() {
        assert_eq!(
            DomainError::EmptyName.to_string(),
            "pack name must not be empty"
        );
        assert_eq!(
            DomainError::InvalidName("TDD".to_string()).to_string(),
            "invalid pack name: TDD"
        );
        assert_eq!(
            DomainError::InstallPathOutsideTarget("/etc".to_string()).to_string(),
            "installed path escapes target root: /etc"
        );
        assert_eq!(
            DomainError::ReservedDestination("packs_index.toml".to_string()).to_string(),
            "reserved destination (packs_index.toml): packs_index.toml"
        );
    }
}
