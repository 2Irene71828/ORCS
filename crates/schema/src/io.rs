//! Converting a specification to and from JSON text, and reading and writing the file.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::Path;

use crate::error::SchemaError;
use crate::model::{SCHEMA_VERSION, Specification};

/// Convert a specification to JSON text.
///
/// In: the specification. Out: pretty-printed JSON followed by one '"\n"'.
/// Fails: 'Json'.
pub fn specification_to_json(spec: &Specification) -> Result<String, SchemaError> {
    todo!("write this body from the doc comment above")
}

/// Write a specification to a file, replacing any existing file.
///
/// In: the specification and the path. Out: nothing.
/// Fails: 'Json'; 'Io' with 'path' set to the argument.
pub fn write_specification(spec: &Specification, path: &Path) -> Result<(), SchemaError> {
    todo!("write this body from the doc comment above")
}

/// Parse JSON text into a specification.
///
/// In: the text. Out: the specification. The text is parsed first; only then is
/// 'schema_version' compared with 'SCHEMA_VERSION'.
/// Fails: 'Json' (including unknown fields), 'UnsupportedVersion'.
pub fn parse_specification(text: &str) -> Result<Specification, SchemaError> {
    todo!("write this body from the doc comment above")
}

/// Read a specification file.
///
/// In: the path. Out: the specification.
/// Fails: 'Io' with 'path' set to the argument, or whatever 'parse_specification' returns.
pub fn read_specification(path: &Path) -> Result<Specification, SchemaError> {
    todo!("write this body from the doc comment above")
}

/// The JSON Schema of the specification file, generated from the Rust types.
///
/// In: nothing. Out: pretty-printed JSON Schema followed by one '"\n"'.
/// Fails: 'Json'.
pub fn specification_schema_json() -> Result<String, SchemaError> {
    todo!("write this body from the doc comment above")
}
