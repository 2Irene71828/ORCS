use elf::error::ElfError;
use elf::needed::needed_libraries;
use test_support::test_fixture_path;

/// Read a committed test file.
fn fixture_bytes(name: &str) -> Vec<u8> {
    std::fs::read(test_fixture_path(&format!("test_bin/{name}"))).unwrap()
}

/// The names in a list of entries, in order.
fn names(data: &[u8]) -> Vec<String> {
    needed_libraries(data)
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

/// test_bin/test_hello_dynamic gives exactly the libraries that `readelf -d` shows as NEEDED. Take the expected names from readelf, not from this program.
#[test]
fn test_dynamic_lists_libc() {
    assert_eq!(names(&fixture_bytes("test_hello_dynamic")), ["libc.so.6"]);
}

/// test_bin/test_nolibc_counts gives an empty list.
#[test]
fn test_static_has_no_libraries() {
    assert!(
        needed_libraries(&fixture_bytes("test_nolibc_counts"))
            .unwrap()
            .is_empty()
    );
}

/// test_bin/test_two_libs: readelf lists libm.so.6 before libc.so.6; the function must return them in sorted order (libc.so.6 first).
#[test]
fn test_two_libs_are_sorted() {
    assert_eq!(
        names(&fixture_bytes("test_two_libs")),
        ["libc.so.6", "libm.so.6"]
    );
}

/// needed_libraries / required_symbol_versions given the five bytes b"hello" returns NotElf.
#[test]
fn test_rejects_non_elf_bytes() {
    match needed_libraries(b"hello") {
        Err(ElfError::NotElf) => {}
        other => panic!("expected Err(ElfError::NotElf), got {other:?}"),
    }
}
