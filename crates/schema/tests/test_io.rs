// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use schema::error::SchemaError;
use schema::io::{
    parse_specification, read_specification, specification_to_json, write_specification,
};
use schema::model::{
    CpuFeatureEntry, LibraryEntry, SCHEMA_VERSION, Source, Specification, SymbolVersionEntry,
    SyscallEntry, SyscallResult,
};
use std::path::Path;
use test_support::{test_assert_text_matches_file, test_expected_path, test_fixture_path};

/// The same content as `test_specs/test_spec_example.json`, built by hand.
fn example_specification() -> Specification {
    todo!("write this body from the doc comment above")
}

/// The text of Specification::new("x") equals tests/test_regression/test_expected_empty_spec.json (use test_assert_text_matches_file).
#[test]
fn test_empty_specification_text_matches_expected_file() {
    todo!("write this body from the doc comment above")
}

/// A specification with one entry in each of the four lists, converted to text and parsed back, equals the original.
#[test]
fn test_roundtrip_in_memory() {
    todo!("write this body from the doc comment above")
}

/// Reading test_specs/test_spec_example.json gives exactly the value of example_specification().
#[test]
fn test_read_example_file_matches_expected_struct() {
    todo!("write this body from the doc comment above")
}

/// Reading test_specs/test_spec_bad_version.json gives UnsupportedVersion with found 2 and expected 1.
#[test]
fn test_rejects_unsupported_version() {
    todo!("write this body from the doc comment above")
}

/// Reading test_specs/test_spec_unknown_field.json gives Json.
#[test]
fn test_rejects_unknown_field() {
    todo!("write this body from the doc comment above")
}

/// Reading test_specs/test_spec_not_json.txt gives Json.
#[test]
fn test_rejects_text_that_is_not_json() {
    todo!("write this body from the doc comment above")
}

/// Reading a path that does not exist gives Io, and the path inside the error equals the path given.
#[test]
fn test_missing_file_is_io_error_with_path() {
    todo!("write this body from the doc comment above")
}

/// Write to std::env::temp_dir().join(format!("test_orcs_{}.json", std::process::id())), read it back, delete the file, and assert that the two specifications are equal.
#[test]
fn test_write_then_read_file() {
    todo!("write this body from the doc comment above")
}
