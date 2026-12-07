//! The one error type of the 'schema' crate.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::PathBuf;

/// Everything that can go wrong when reading, writing or checking a specification file.
#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    /// A file could not be read or written. 'path' is the path that was given to the function.
    #[error("{}: {source}", .path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The text is not valid JSON, or does not fit the types (wrong type, missing field,
    /// unknown field).
    #[error("invalid specification JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The JSON is valid, but 'schema_version' is not the one this program reads.
    #[error("unsupported schema_version {found} (this ORCS reads {expected})")]
    UnsupportedVersion { found: u32, expected: u32 },
}
