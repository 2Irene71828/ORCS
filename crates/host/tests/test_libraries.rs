// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]
use std::path::PathBuf;

use host::error::HostError;
use host::libraries::{find_library, read_defined_versions};
use test_support::test_fixture_path;

/// Absolute path of test_sysfiles/<name>.
fn sysfiles(name: &str) -> PathBuf {
    test_fixture_path(&format!("test_sysfiles/{name}"))
}

/// Both test_lib_old and test_lib_new have libc.so.6; with [old, new] the result is the one in old.
#[test]
fn test_find_library_first_directory_wins() {
    todo!("write this body from the doc comment above")
}

/// Only test_lib_new has libm.so.6; with [old, new] the result is the one in new.
#[test]
fn test_find_library_skips_directory_without_it() {
    todo!("write this body from the doc comment above")
}

/// test_lib_old alone does not have libm.so.6, so the result is None.
#[test]
fn test_find_library_not_found_is_none() {
    todo!("write this body from the doc comment above")
}

/// A directory that does not exist, followed by test_lib_old: libc.so.6 is still found in test_lib_old.
#[test]
fn test_find_library_ignores_missing_directory() {
    todo!("write this body from the doc comment above")
}

/// The name "test_lib_old/libc.so.6" contains `/`, so it gives None even with test_sysfiles as directory.
#[test]
fn test_name_with_slash_is_not_searched() {
    todo!("write this body from the doc comment above")
}

/// The old fake libc defines exactly GLIBC_2.2.5 and GLIBC_2.31.
#[test]
fn test_read_defined_versions_of_old_fake_libc() {
    todo!("write this body from the doc comment above")
}

/// test_bin/test_not_elf.txt is not ELF, so the result is Err(HostError::Elf(..)).
#[test]
fn test_read_defined_versions_of_non_elf_is_error() {
    todo!("write this body from the doc comment above")
}
