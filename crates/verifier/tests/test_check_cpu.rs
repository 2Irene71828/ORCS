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
    let path = sample("test_cpuinfo_avx2.txt");
    let env = env_with_cpuinfo(path.clone());
    assert_eq!(
        judge_cpu_feature("AVX2", Some("avx2"), &env),
        (
            Verdict::Satisfied,
            format!("flag avx2 is present in {}", path.display())
        )
    );
}

/// AVX2 / avx2 with test_cpuinfo_no_avx2.txt: Missing, evidence "flag avx2 is not present in <path>".
#[test]
fn test_flag_absent_is_missing() {
    let path = sample("test_cpuinfo_no_avx2.txt");
    let env = env_with_cpuinfo(path.clone());
    assert_eq!(
        judge_cpu_feature("AVX2", Some("avx2"), &env),
        (
            Verdict::Missing,
            format!("flag avx2 is not present in {}", path.display())
        )
    );
}

/// FOO with flag None: Unknown, evidence "no cpuinfo flag is known for FOO" (the file is not read).
#[test]
fn test_unmapped_flag_is_unknown() {
    let env = env_with_cpuinfo(PathBuf::from("/nonexistent"));
    assert_eq!(
        judge_cpu_feature("FOO", None, &env),
        (
            Verdict::Unknown,
            "no cpuinfo flag is known for FOO".to_string()
        )
    );
}

/// AVX2 / avx2 with a cpuinfo path that does not exist: Unknown, evidence starts with
/// "cannot read CPU flags: ".
#[test]
fn test_unreadable_cpuinfo_is_unknown() {
    let env = env_with_cpuinfo(PathBuf::from("/nonexistent/test_cpuinfo"));
    let (verdict, evidence) = judge_cpu_feature("AVX2", Some("avx2"), &env);
    assert_eq!(verdict, Verdict::Unknown);
    assert!(evidence.starts_with("cannot read CPU flags: "));
}

/// AVX2 / avx2 with test_cpuinfo_mixed.txt (only CPU 0 has avx2): Missing.
#[test]
fn test_mixed_cpus_give_missing() {
    let env = env_with_cpuinfo(sample("test_cpuinfo_mixed.txt"));
    let (verdict, _) = judge_cpu_feature("AVX2", Some("avx2"), &env);
    assert_eq!(verdict, Verdict::Missing);
}
