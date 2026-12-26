use std::path::PathBuf;

use test_support::test_fixture_path;
use verifier::check::{VerifyEnv, judge_library};
use verifier::report::Verdict;

/// An environment with these library directories (under test_sysfiles/) and no real cpuinfo.
fn env_with_dirs(names: &[&str]) -> VerifyEnv {
    let mut dirs = Vec::new();
    for name in names {
        dirs.push(test_fixture_path(&format!("test_sysfiles/{name}")));
    }
    VerifyEnv {
        cpuinfo_path: PathBuf::from("/nonexistent"),
        library_dirs: dirs,
    }
}

/// libc.so.6 with test_lib_old: Satisfied, evidence "found at <test_lib_old>/libc.so.6".
#[test]
fn test_library_found_is_satisfied() {
    let env = env_with_dirs(&["test_lib_old"]);
    let path = test_fixture_path("test_sysfiles/test_lib_old/libc.so.6");
    assert_eq!(
        judge_library("libc.so.6", &env),
        (Verdict::Satisfied, format!("found at {}", path.display()))
    );
}

/// libm.so.6 with [test_lib_old, test_does_not_exist]: Missing, evidence
/// "not found in: <test_lib_old>, <test_does_not_exist>" (both directories, in order).
#[test]
fn test_library_not_found_is_missing() {
    let env = env_with_dirs(&["test_lib_old", "test_does_not_exist"]);
    let first = test_fixture_path("test_sysfiles/test_lib_old");
    let second = test_fixture_path("test_sysfiles/test_does_not_exist");
    assert_eq!(
        judge_library("libm.so.6", &env),
        (
            Verdict::Missing,
            format!("not found in: {}, {}", first.display(), second.display())
        )
    );
}

/// libc.so.6 with [test_lib_new, test_lib_old]: the evidence names the file in test_lib_new.
#[test]
fn test_library_first_directory_wins() {
    let env = env_with_dirs(&["test_lib_new", "test_lib_old"]);
    let path = test_fixture_path("test_sysfiles/test_lib_new/libc.so.6");
    assert_eq!(
        judge_library("libc.so.6", &env),
        (Verdict::Satisfied, format!("found at {}", path.display()))
    );
}
