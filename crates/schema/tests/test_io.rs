// SKELETON: remove the next line when this file is finished.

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
    let mut spec = Specification::new("example");
    spec.libraries.push(LibraryEntry{
        name:"libc.so.6".to_string(),
        source: Source::StaticElf,
    });
    spec.symbol_versions.push(SymbolVersionEntry{
        library:"libc.so.6".to_string(),
        version:"GLIBC_2.34".to_string(),
        source: Source::StaticElf,
    });
    spec.cpu_features.push(CpuFeatureEntry{
        feature:"AVX2".to_string(),
        cpuinfo_flag:Some("avx2".to_string()),
        source: Source::StaticElf,
        
    });
    spec.syscalls.push(SyscallEntry{
        number: 39,
        name:"getpid".to_string(),
        calls:3,
        results: vec![SyscallResult {errno: 0, count: 3}],
        source: Source::Observed,
    });
    spec
}

/// The text of Specification::new("x") equals tests/test_regression/test_expected_empty_spec.json (use test_assert_text_matches_file).
#[test]
fn test_empty_specification_text_matches_expected_file() {
    let spec = Specification::new("x");
    let text=specification_to_json(&spec).unwrap();
    test_assert_text_matches_file(&text,&test_expected_path("test_expected_empty_spec.json"));
}

/// A specification with one entry in each of the four lists, converted to text and parsed back, equals the original.
#[test]
fn test_roundtrip_in_memory() {
    let original=example_specification();
    let text=specification_to_json(&original).unwrap();
    let parsed=parse_specification(&text).unwrap();
    assert_eq!(original,parsed);
}

/// Reading test_specs/test_spec_example.json gives exactly the value of example_specification().
#[test]
fn test_read_example_file_matches_expected_struct() {
    let path=test_fixture_path("test_specs/test_spec_example.json");
    let spec=read_specification(&path).unwrap();
    assert_eq!(spec,example_specification());
}

/// Reading test_specs/test_spec_bad_version.json gives UnsupportedVersion with found 2 and expected 1.
#[test]
fn test_rejects_unsupported_version() {
    let path = test_fixture_path("test_specs/test_spec_bad_version.json");
     let result=read_specification(&path);
        match result {
        Err(SchemaError::UnsupportedVersion { found, expected }) => {
            assert_eq!(found, 2);
            assert_eq!(expected, 1);
        }
        other => panic!("expected UnsupportedVersion, got {other:?}"),
    }


}

/// Reading test_specs/test_spec_unknown_field.json gives Json.
#[test]
fn test_rejects_unknown_field() {
    let path = test_fixture_path("test_specs/test_spec_unknown_field.json");
    let result = read_specification(&path);
    assert!(matches!(result, Err(SchemaError::Json(_))), "got {result:?}");
}
/// Reading test_specs/test_spec_not_json.txt gives Json.
#[test]
fn test_rejects_text_that_is_not_json() {
    let path = test_fixture_path("test_specs/test_spec_not_json.txt");
    let result = read_specification(&path);
    assert!(matches!(result, Err(SchemaError::Json(_))), "got {result:?}");
}

/// Reading a path that does not exist gives Io, and the path inside the error equals the path given.
#[test]
fn test_missing_file_is_io_error_with_path() {
    let missing = Path::new("/this/path/does/not/exist/test_missing.json");
    let result=read_specification(missing);
    match result{
        Err(SchemaError::Io {path, ..} )=> assert_eq!(path,missing),
        other=>panic!("expected Io,got {other:?}"),
        }
    
}

/// Write to std::env::temp_dir().join(format!("test_orcs_{}.json", std::process::id())), read it back, delete the file, and assert that the two specifications are equal.
#[test]
fn test_write_then_read_file() {
    let path = std::env::temp_dir().join(format!("test_orcs_{}.json", std::process::id()));
    let original=example_specification();
    write_specification(&original,&path).unwrap();
    let read_back=read_specification(&path);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(original,read_back.unwrap());
}
