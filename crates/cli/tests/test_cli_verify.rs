use std::process::{Command, Output};

use test_support::{test_assert_text_matches_file, test_expected_path, test_repo_root};

/// The specification and sample files used by every test, relative to the repository root.
const SPEC: &str = "tests/test_fixtures/test_specs/test_spec_hello.json";
const CPU_AVX2: &str = "tests/test_fixtures/test_sysfiles/test_cpuinfo_avx2.txt";
const CPU_NO_AVX2: &str = "tests/test_fixtures/test_sysfiles/test_cpuinfo_no_avx2.txt";
const LIB_OLD: &str = "tests/test_fixtures/test_sysfiles/test_lib_old";
const LIB_NEW: &str = "tests/test_fixtures/test_sysfiles/test_lib_new";

/// Run `orcs` from the repository root with the given arguments.
fn run_orcs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orcs"))
        .current_dir(test_repo_root())
        .args(args)
        .output()
        .unwrap()
}

/// Standard output as text.
fn stdout_text(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

/// verify with test_cpuinfo_avx2.txt and test_lib_old exits with 1 (GLIBC_2.34 is Missing) and
/// prints text equal to test_expected_verify_hello_old.txt.
#[test]
fn test_verify_old_libc_exits_1_and_matches_expected_file() {
    let output = run_orcs(&[
        "verify",
        SPEC,
        "--cpuinfo",
        CPU_AVX2,
        "--library-dir",
        LIB_OLD,
    ]);
    assert_eq!(output.status.code(), Some(1));
    test_assert_text_matches_file(
        &stdout_text(&output),
        &test_expected_path("test_expected_verify_hello_old.txt"),
    );
}

/// verify with test_cpuinfo_avx2.txt and test_lib_new exits with 0 and prints text equal to
/// test_expected_verify_hello_new.txt.
#[test]
fn test_verify_new_libc_exits_0_and_matches_expected_file() {
    let output = run_orcs(&[
        "verify",
        SPEC,
        "--cpuinfo",
        CPU_AVX2,
        "--library-dir",
        LIB_NEW,
    ]);
    assert_eq!(output.status.code(), Some(0));
    test_assert_text_matches_file(
        &stdout_text(&output),
        &test_expected_path("test_expected_verify_hello_new.txt"),
    );
}

/// verify with test_cpuinfo_no_avx2.txt and test_lib_new exits with 1, and standard output
/// contains "[Missing] CPU feature AVX2".
#[test]
fn test_verify_without_avx2_exits_1() {
    let output = run_orcs(&[
        "verify",
        SPEC,
        "--cpuinfo",
        CPU_NO_AVX2,
        "--library-dir",
        LIB_NEW,
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout_text(&output).contains("[Missing] CPU feature AVX2"));
}

/// verify with test_lib_new and a cpuinfo path that does not exist: nothing is Missing, the CPU
/// check is Unknown, so the exit code is 3 and standard output contains "[Unknown] CPU feature AVX2"
/// and "0 Missing, 1 Unknown.".
#[test]
fn test_verify_unknown_exits_3() {
    let output = run_orcs(&[
        "verify",
        SPEC,
        "--cpuinfo",
        "/nonexistent",
        "--library-dir",
        LIB_NEW,
    ]);
    assert_eq!(output.status.code(), Some(3));
    let text = stdout_text(&output);
    assert!(text.contains("[Unknown] CPU feature AVX2"));
    assert!(text.contains("0 Missing, 1 Unknown."));
}

/// verify --dry-run with test_cpuinfo_avx2.txt and test_lib_old exits with 0 and prints text
/// equal to test_expected_verify_hello_dry_run.txt.
#[test]
fn test_dry_run_matches_expected_file() {
    let output = run_orcs(&[
        "verify",
        SPEC,
        "--dry-run",
        "--cpuinfo",
        CPU_AVX2,
        "--library-dir",
        LIB_OLD,
    ]);
    assert_eq!(output.status.code(), Some(0));
    test_assert_text_matches_file(
        &stdout_text(&output),
        &test_expected_path("test_expected_verify_hello_dry_run.txt"),
    );
}

/// verify --dry-run with --library-dir /nonexistent and --cpuinfo /nonexistent exits with 0 and
/// prints 4 lines starting with "1. ", "2. ", "3. ", "4. ". (A real run with these options
/// could not exit with 0, so this proves nothing was tested.)
#[test]
fn test_dry_run_performs_no_test() {
    let output = run_orcs(&[
        "verify",
        SPEC,
        "--dry-run",
        "--cpuinfo",
        "/nonexistent",
        "--library-dir",
        "/nonexistent",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let text = stdout_text(&output);
    let mut numbered = 0;
    for line in text.lines() {
        if line.starts_with(&format!("{}. ", numbered + 1)) {
            numbered += 1;
        }
    }
    assert_eq!(numbered, 4);
}

/// verify with a specification path that does not exist exits with 2, and standard error
/// contains that path.
#[test]
fn test_verify_missing_specification_exits_2() {
    let missing = "tests/test_fixtures/test_specs/test_does_not_exist.json";
    let output = run_orcs(&["verify", missing]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains(missing));
}
