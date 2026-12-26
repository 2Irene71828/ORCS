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
    let dirs = [sysfiles("test_lib_old"), sysfiles("test_lib_new")];
    assert_eq!(
        find_library("libc.so.6", &dirs),
        Some(sysfiles("test_lib_old").join("libc.so.6"))
    );
}

/// Only test_lib_new has libm.so.6; with [old, new] the result is the one in new.
#[test]
fn test_find_library_skips_directory_without_it() {
    let dirs = [sysfiles("test_lib_old"), sysfiles("test_lib_new")];
    assert_eq!(
        find_library("libm.so.6", &dirs),
        Some(sysfiles("test_lib_new").join("libm.so.6"))
    );
}

/// test_lib_old alone does not have libm.so.6, so the result is None.
#[test]
fn test_find_library_not_found_is_none() {
    assert_eq!(find_library("libm.so.6", &[sysfiles("test_lib_old")]), None);
}

/// A directory that does not exist, followed by test_lib_old: libc.so.6 is still found in test_lib_old.
#[test]
fn test_find_library_ignores_missing_directory() {
    let dirs = [PathBuf::from("/nonexistent"), sysfiles("test_lib_old")];
    assert_eq!(
        find_library("libc.so.6", &dirs),
        Some(sysfiles("test_lib_old").join("libc.so.6"))
    );
}

/// The name "test_lib_old/libc.so.6" contains `/`, so it gives None even with test_sysfiles as directory.
#[test]
fn test_name_with_slash_is_not_searched() {
    let dirs = [test_fixture_path("test_sysfiles")];
    assert_eq!(find_library("test_lib_old/libc.so.6", &dirs), None);
}

/// The old fake libc defines exactly GLIBC_2.2.5 and GLIBC_2.31.
#[test]
fn test_read_defined_versions_of_old_fake_libc() {
    let versions = read_defined_versions(&sysfiles("test_lib_old/libc.so.6")).unwrap();
    assert_eq!(versions, ["GLIBC_2.2.5", "GLIBC_2.31"]);
}

/// test_bin/test_not_elf.txt is not ELF, so the result is Err(HostError::Elf(..)).
#[test]
fn test_read_defined_versions_of_non_elf_is_error() {
    match read_defined_versions(&test_fixture_path("test_bin/test_not_elf.txt")) {
        Err(HostError::Elf(_)) => {}
        other => panic!("expected Err(HostError::Elf(..)), got {other:?}"),
    }
}
