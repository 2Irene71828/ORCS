use elf::versions::defined_symbol_versions;
use test_support::test_fixture_path;

/// Read a committed test file.
fn fixture_bytes(rel: &str) -> Vec<u8> {
    std::fs::read(test_fixture_path(rel)).unwrap()
}

/// test_sysfiles/test_lib_old/libc.so.6 defines exactly GLIBC_2.2.5 and GLIBC_2.31 (`readelf -V`
/// also shows `libc.so.6` with flag BASE; that one must not be in the list).
#[test]
fn test_defined_versions_of_old_fake_libc() {
    let versions = defined_symbol_versions(&fixture_bytes("test_sysfiles/test_lib_old/libc.so.6"));
    assert_eq!(versions.unwrap(), ["GLIBC_2.2.5", "GLIBC_2.31"]);
}

/// test_sysfiles/test_lib_new/libc.so.6 defines GLIBC_2.2.5, GLIBC_2.31 and GLIBC_2.34. The
/// parent names that `readelf -V` prints under GLIBC_2.31 and GLIBC_2.34 must not be repeated.
#[test]
fn test_defined_versions_of_new_fake_libc() {
    let versions = defined_symbol_versions(&fixture_bytes("test_sysfiles/test_lib_new/libc.so.6"));
    assert_eq!(
        versions.unwrap(),
        ["GLIBC_2.2.5", "GLIBC_2.31", "GLIBC_2.34"]
    );
}

/// test_bin/test_hello_dynamic is a program, not a library: it defines no versions, so the list
/// is empty.
#[test]
fn test_program_defines_no_versions() {
    let versions = defined_symbol_versions(&fixture_bytes("test_bin/test_hello_dynamic"));
    assert!(versions.unwrap().is_empty());
}
