//! Converting a specification to and from JSON text, and reading and writing the file.

use std::path::Path;

use crate::error::SchemaError;
use crate::model::{SCHEMA_VERSION, Specification};

/// Convert a specification to JSON text.
///
/// In: the specification. Out: pretty-printed JSON followed by one '"\n"'.
/// Fails: 'Json'.
pub fn specification_to_json(spec: &Specification) -> Result<String, SchemaError> {
    let mut text = serde_json::to_string_pretty(spec)?;
    text.push('\n');
    Ok(text)
}

/// Write a specification to a file, replacing any existing file.
///
/// In: the specification and the path. Out: nothing.
/// Fails: 'Json'; 'Io' with 'path' set to the argument.
pub fn write_specification(spec: &Specification, path: &Path) -> Result<(), SchemaError> {
    let text = specification_to_json(spec)?;
    match std::fs::write(path, text) {
        Ok(()) => Ok(()),
        Err(source) => Err(SchemaError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Parse JSON text into a specification.
///
/// In: the text. Out: the specification. The text is parsed first; only then is
/// 'schema_version' compared with 'SCHEMA_VERSION'.
/// Fails: 'Json' (including unknown fields), 'UnsupportedVersion'.
pub fn parse_specification(text: &str) -> Result<Specification, SchemaError> {
    let spec: Specification = serde_json::from_str(text)?;
    if spec.schema_version != SCHEMA_VERSION {
        return Err(SchemaError::UnsupportedVersion {
            found: spec.schema_version,
            expected: SCHEMA_VERSION,
        });
    }
    Ok(spec)
}

/// Read a specification file.
///
/// In: the path. Out: the specification.
/// Fails: 'Io' with 'path' set to the argument, or whatever 'parse_specification' returns.
pub fn read_specification(path: &Path) -> Result<Specification, SchemaError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(source) => {
            return Err(SchemaError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    parse_specification(&text)
}

/// The JSON Schema of the specification file, generated from the Rust types.
///
/// In: nothing. Out: pretty-printed JSON Schema followed by one '"\n"'.
/// Fails: 'Json'.
pub fn specification_schema_json() -> Result<String, SchemaError> {
    let schema = schemars::schema_for!(Specification);
    let mut text = serde_json::to_string_pretty(&schema)?;
    text.push('\n');
    Ok(text)
}
