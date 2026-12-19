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
    let data = fixture_bytes("test_hello_dynamic");
    assert!(validate_elf_bytes(&data).is_ok());
}

/// validate_elf_bytes accepts test_bin/test_nolibc_counts.
#[test]
fn test_accepts_static_executable() {
    let data = fixture_bytes("test_nolibc_counts");
    assert!(validate_elf_bytes(&data).is_ok());
}

/// test_bin/test_script.sh gives Script.
#[test]
fn test_rejects_script() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_not_elf.txt gives NotElf.
#[test]
fn test_rejects_text_file() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_empty gives NotElf.
#[test]
fn test_rejects_empty_file() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_elf32 gives Not64Bit.
#[test]
fn test_rejects_32_bit() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_wrong_machine gives NotX86_64.
#[test]
fn test_rejects_wrong_machine() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_truncated gives Malformed.
#[test]
fn test_rejects_truncated_file() {
    todo!("write this body from the doc comment above")
}

/// The number of bytes read from test_bin/test_hello_dynamic equals the file size from std::fs::metadata.
#[test]
fn test_read_elf_file_returns_file_bytes() {
    todo!("write this body from the doc comment above")
}

/// Reading a path that does not exist gives Io, and the path inside the error equals the path given.
#[test]
fn test_missing_file_is_io_error_with_path() {
    todo!("write this body from the doc comment above")
}
