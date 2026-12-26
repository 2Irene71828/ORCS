use elf::error::ElfError;
use elf::versions::required_symbol_versions;
use test_support::test_fixture_path;

/// Read a committed test file.
fn fixture_bytes(name: &str) -> Vec<u8> {
    std::fs::read(test_fixture_path(&format!("test_bin/{name}"))).unwrap()
}

/// The (library, version) pairs of a file, in order.
fn pairs(data: &[u8]) -> Vec<(String, String)> {
    required_symbol_versions(data)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.library, entry.version))
        .collect()
}

/// test_bin/test_hello_dynamic gives exactly the versions that `readelf -V` lists under "Version needs", each with library libc.so.6. Take the expected values from readelf.
#[test]
fn test_required_versions_of_hello() {
    let expected = [
        ("libc.so.6".to_string(), "GLIBC_2.2.5".to_string()),
        ("libc.so.6".to_string(), "GLIBC_2.34".to_string()),
    ];
    assert_eq!(pairs(&fixture_bytes("test_hello_dynamic")), expected);
}

/// test_bin/test_nolibc_counts gives an empty list.
#[test]
fn test_static_has_no_required_versions() {
    let versions = required_symbol_versions(&fixture_bytes("test_nolibc_counts")).unwrap();
    assert!(versions.is_empty());
}

/// test_bin/test_fork_thread: `readelf -V` shows GLIBC_2.4 first; the function must return the versions in text order (GLIBC_2.2.5, GLIBC_2.34, GLIBC_2.4).
#[test]
fn test_required_versions_are_sorted_as_text() {
    // `readelf -V` shows GLIBC_2.4 first; text order puts GLIBC_2.34 before GLIBC_2.4.
    let versions: Vec<String> = pairs(&fixture_bytes("test_fork_thread"))
        .into_iter()
        .map(|(_, version)| version)
        .collect();
    assert_eq!(versions, ["GLIBC_2.2.5", "GLIBC_2.34", "GLIBC_2.4"]);
}

/// needed_libraries / required_symbol_versions given the five bytes b"hello" returns NotElf.
#[test]
fn test_rejects_non_elf_bytes() {
    match required_symbol_versions(b"hello") {
        Err(ElfError::NotElf) => {}
        other => panic!("expected Err(ElfError::NotElf), got {other:?}"),
    }
}
