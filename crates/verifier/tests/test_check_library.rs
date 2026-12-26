// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]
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
    todo!("write this body from the doc comment above")
}

/// libm.so.6 with [test_lib_old, test_does_not_exist]: Missing, evidence
/// "not found in: <test_lib_old>, <test_does_not_exist>" (both directories, in order).
#[test]
fn test_library_not_found_is_missing() {
    todo!("write this body from the doc comment above")
}

/// libc.so.6 with [test_lib_new, test_lib_old]: the evidence names the file in test_lib_new.
#[test]
fn test_library_first_directory_wins() {
    todo!("write this body from the doc comment above")
}
