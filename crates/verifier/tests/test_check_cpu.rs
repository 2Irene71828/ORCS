// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]
use std::path::PathBuf;

use test_support::test_fixture_path;
use verifier::check::{VerifyEnv, judge_cpu_feature};
use verifier::report::Verdict;

/// An environment that reads this cpuinfo file and has no library directories.
fn env_with_cpuinfo(cpuinfo: PathBuf) -> VerifyEnv {
    VerifyEnv {
        cpuinfo_path: cpuinfo,
        library_dirs: Vec::new(),
    }
}

/// Absolute path of test_sysfiles/<name>.
fn sample(name: &str) -> PathBuf {
    test_fixture_path(&format!("test_sysfiles/{name}"))
}

/// AVX2 / avx2 with test_cpuinfo_avx2.txt: Satisfied, evidence "flag avx2 is present in <path>".
#[test]
fn test_flag_present_is_satisfied() {
    todo!("write this body from the doc comment above")
}

/// AVX2 / avx2 with test_cpuinfo_no_avx2.txt: Missing, evidence "flag avx2 is not present in <path>".
#[test]
fn test_flag_absent_is_missing() {
    todo!("write this body from the doc comment above")
}

/// FOO with flag None: Unknown, evidence "no cpuinfo flag is known for FOO" (the file is not read).
#[test]
fn test_unmapped_flag_is_unknown() {
    todo!("write this body from the doc comment above")
}

/// AVX2 / avx2 with a cpuinfo path that does not exist: Unknown, evidence starts with
/// "cannot read CPU flags: ".
#[test]
fn test_unreadable_cpuinfo_is_unknown() {
    todo!("write this body from the doc comment above")
}

/// AVX2 / avx2 with test_cpuinfo_mixed.txt (only CPU 0 has avx2): Missing.
#[test]
fn test_mixed_cpus_give_missing() {
    todo!("write this body from the doc comment above")
}
