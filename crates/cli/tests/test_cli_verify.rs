// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]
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
    todo!("write this body from the doc comment above")
}

/// verify with test_cpuinfo_avx2.txt and test_lib_new exits with 0 and prints text equal to
/// test_expected_verify_hello_new.txt.
#[test]
fn test_verify_new_libc_exits_0_and_matches_expected_file() {
    todo!("write this body from the doc comment above")
}

/// verify with test_cpuinfo_no_avx2.txt and test_lib_new exits with 1, and standard output
/// contains "[Missing] CPU feature AVX2".
#[test]
fn test_verify_without_avx2_exits_1() {
    todo!("write this body from the doc comment above")
}

/// verify with test_lib_new and a cpuinfo path that does not exist: nothing is Missing, the CPU
/// check is Unknown, so the exit code is 3 and standard output contains "[Unknown] CPU feature AVX2"
/// and "0 Missing, 1 Unknown.".
#[test]
fn test_verify_unknown_exits_3() {
    todo!("write this body from the doc comment above")
}

/// verify --dry-run with test_cpuinfo_avx2.txt and test_lib_old exits with 0 and prints text
/// equal to test_expected_verify_hello_dry_run.txt.
#[test]
fn test_dry_run_matches_expected_file() {
    todo!("write this body from the doc comment above")
}

/// verify --dry-run with --library-dir /nonexistent and --cpuinfo /nonexistent exits with 0 and
/// prints 4 lines starting with "1. ", "2. ", "3. ", "4. ". (A real run with these options
/// could not exit with 0, so this proves nothing was tested.)
#[test]
fn test_dry_run_performs_no_test() {
    todo!("write this body from the doc comment above")
}

/// verify with a specification path that does not exist exits with 2, and standard error
/// contains that path.
#[test]
fn test_verify_missing_specification_exits_2() {
    todo!("write this body from the doc comment above")
}
