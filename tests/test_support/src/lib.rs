//! Helpers shared by the test files of every crate. Only test code depends on this crate.
//! `unwrap` and `expect` are allowed here: a failure here is a failed test.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::{Path, PathBuf};

/// Absolute path of the repository root.
///
/// In: nothing. Out: the root folder (the one holding the top `Cargo.toml`).
/// Fails: never.
pub fn test_repo_root() -> PathBuf {
    todo!("write this body from the doc comment above")
}

/// Absolute path of a file under `tests/test_fixtures/`.
///
/// In: a path relative to `tests/test_fixtures/`, for example `"test_bin/test_hello_dynamic"`.
/// Out: the absolute path. Fails: never.
pub fn test_fixture_path(rel: &str) -> PathBuf {
    todo!("write this body from the doc comment above")
}

/// Absolute path of a file under `tests/test_regression/` (the hand-written expected outputs).
///
/// In: a path relative to `tests/test_regression/`. Out: the absolute path. Fails: never.
pub fn test_expected_path(rel: &str) -> PathBuf {
    todo!("write this body from the doc comment above")
}

/// Compare text produced by the code under test with an expected file.
///
/// In: the actual text and the path of the expected file. Out: nothing.
/// Panics if the file cannot be read (the message contains the path), or if the texts differ
/// (the message contains the path, the number of the first differing line, and both texts).
/// There is deliberately no mode that rewrites the expected file.
pub fn test_assert_text_matches_file(actual: &str, expected_file: &Path) {
    todo!("write this body from the doc comment above")
}
