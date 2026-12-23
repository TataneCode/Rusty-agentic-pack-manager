use thiserror::Error;

use crate::domain::error::DomainError;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("domain error: {0}")]
    Domain(#[from] DomainError),
    #[error("pack not found: {0}")]
    PackNotFound(String),
    #[error("file not found: {0}")]
    FileNotFound(String),
    #[error("not a directory: {0}")]
    NotADirectory(String),
    #[error("invalid pack manifest {path}: {message}")]
    InvalidManifest { path: String, message: String },
    #[error("invalid configuration file {path}: {message}")]
    InvalidConfig { path: String, message: String },
    #[error("invalid name '{name}' for {context}")]
    InvalidName { context: String, name: String },
    #[error("destination already exists: {0}")]
    DestinationExists(String),
    #[error("no install of '{0}' recorded in this target")]
    InstallNotFound(String),
    #[error("pack already exists: {0}")]
    PackAlreadyExists(String),
    #[error("no pack content found in {0} (expected one of: agents/, skills/, rules/, commands/)")]
    NoPackContent(String),
    #[error("usage error: {0}")]
    Usage(String),
    #[error("install failed: {cause}; rollback incomplete: {cleanup}")]
    RollbackIncomplete { cause: String, cleanup: String },
    #[error("io error on {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}
