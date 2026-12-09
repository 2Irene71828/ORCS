//! Helpers shared by the test files of every crate. Only test code depends on this crate.
//! 'unwrap' and 'expect' are allowed here: a failure here is a failed test.

use std::path::{Path, PathBuf};

/// Absolute path of the repository root.
///
/// In: nothing. Out: the root folder (the one holding the top 'Cargo.toml').
/// Fails: never.
pub fn test_repo_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is '<root>/tests/test_support' when this crate is compiled,
    // so two '.parent()' calls reach '<root>'.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Absolute path of a file under 'tests/test_fixtures/'.
///
/// In: a path relative to 'tests/test_fixtures/', for example '"test_bin/test_hello_dynamic"'.
/// Out: the absolute path. Fails: never.
pub fn test_fixture_path(rel: &str) -> PathBuf {
    test_repo_root().join("tests/test_fixtures").join(rel)
}

/// Absolute path of a file under 'tests/test_regression/' (the hand-written expected outputs).
///
/// In: a path relative to 'tests/test_regression/'. Out: the absolute path. Fails: never.
pub fn test_expected_path(rel: &str) -> PathBuf {
    test_repo_root().join("tests/test_regression").join(rel)
}

/// Compare text produced by the code under test with an expected file.
///
/// In: the actual text and the path of the expected file. Out: nothing.
/// Panics if the file cannot be read (the message contains the path), or if the texts differ
/// (the message contains the path, the number of the first differing line, and both texts).
/// There is deliberately no mode that rewrites the expected file.
pub fn test_assert_text_matches_file(actual: &str, expected_file: &Path) {
    let expected = match std::fs::read_to_string(expected_file) {
        Ok(text) => text,
        Err(error) => panic!("cannot read {}: {error}", expected_file.display()),
    };
    if actual == expected {
        return;
    }
    // Count the lines at the start that are equal; the next line is the first difference.
    let actual_lines: Vec<&str> = actual.lines().collect();
    let expected_lines: Vec<&str> = expected.lines().collect();
    let shortest = actual_lines.len().min(expected_lines.len());
    let mut index = 0;
    while index < shortest && actual_lines[index] == expected_lines[index] {
        index += 1;
    }
    let first_difference = index + 1;
    panic!(
        "text differs from {} at line {first_difference}\n--- actual ---\n{actual}\n--- expected ---\n{expected}",
        expected_file.display()
    );
}
