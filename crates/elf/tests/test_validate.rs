// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use elf::error::ElfError;
use elf::validate::{read_elf_file, validate_elf_bytes};
use std::path::Path;
use test_support::test_fixture_path;

/// Read a committed test file.
fn fixture_bytes(name: &str) -> Vec<u8> {
    std::fs::read(test_fixture_path(&format!("test_bin/{name}"))).unwrap()
}

/// validate_elf_bytes accepts test_bin/test_hello_dynamic.
#[test]
fn test_accepts_dynamic_executable() {
    todo!("write this body from the doc comment above")
}

/// validate_elf_bytes accepts test_bin/test_nolibc_counts.
#[test]
fn test_accepts_static_executable() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_script.sh gives Script.
#[test]
fn test_rejects_script() {
    let bytes=fixture_bytes("test_script.sh");
    let result=validate_elf_bytes(&bytes);
    assert!(matches!(result,Err(ElfError::Script)),"got {result:?}");
}

/// test_bin/test_not_elf.txt gives NotElf.
#[test]
fn test_rejects_text_file() {
    let bytes=fixture_bytes("test_not_elf.txt");
    let result=validate_elf_bytes(&bytes);
    assert!(matches!(result, Err(ElfError::NotElf)), "got {result:?}");
}

/// test_bin/test_empty gives NotElf.
#[test]
fn test_rejects_empty_file() {
    let bytes=fixture_bytes("test_empty");
    let result = validate_elf_bytes(&bytes);
    assert!(matches!(result, Err(ElfError::NotElf)), "got {result:?}");
}

/// test_bin/test_elf32 gives Not64Bit.
#[test]
fn test_rejects_32_bit() {
    let bytes=fixture_bytes("test_elf32");
    let result=validate_elf_bytes(&bytes);
    assert!(matches!(result,Err(ElfError::Not64Bit)),"got {result:?}");
}

/// test_bin/test_wrong_machine gives NotX86_64.
#[test]
fn test_rejects_wrong_machine() {
    let result = validate_elf_bytes(&fixture_bytes("test_wrong_machine"));
    assert!(
        matches!(result, Err(ElfError::NotX86_64)),
        "expected NotX86_64, got {result:?}"
    );
}

/// test_bin/test_truncated gives Malformed.
#[test]
fn test_rejects_truncated_file() {
    let result = validate_elf_bytes(&fixture_bytes("test_truncated"));
    assert!(
        matches!(result, Err(ElfError::Malformed(_))),
        "expected Malformed, got {result:?}"
    );
}

/// The number of bytes read from test_bin/test_hello_dynamic equals the file size from std::fs::metadata.
#[test]
fn test_read_elf_file_returns_file_bytes() {
    let path = test_fixture_path("test_bin/test_hello_dynamic");
    let bytes = read_elf_file(&path).unwrap();
    let expected_len = std::fs::metadata(&path).unwrap().len();
    assert_eq!(bytes.len() as u64, expected_len);
}

/// Reading a path that does not exist gives Io, and the path inside the error equals the path given.
#[test]
fn test_missing_file_is_io_error_with_path() {
    let missing = Path::new("orcs_nonexistent_file");
    let result = read_elf_file(missing);
    match result {
        Err(ElfError::Io { path, .. }) => assert_eq!(path, missing),
        other => panic!("expected Io error, got {other:?}"),
    }
}
