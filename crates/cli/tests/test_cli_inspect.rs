use std::process::{Command, Output};
use test_support::{test_assert_text_matches_file, test_expected_path, test_repo_root};

/// Run 'orcs' from the repository root with the given arguments.
fn run_orcs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orcs"))
        .current_dir(test_repo_root())
        .args(args)
        .output()
        .unwrap()
}

/// orcs inspect on test_hello_dynamic exits with 0 and prints text equal to test_expected_inspect_hello.json.
#[test]
fn test_inspect_hello_matches_expected_file() {
    let output = run_orcs(&["inspect", "tests/test_fixtures/test_bin/test_hello_dynamic"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    test_assert_text_matches_file(
        &stdout,
        &test_expected_path("test_expected_inspect_hello.json"),
    );
}

/// orcs inspect on test_nolibc_counts exits with 0 and prints text equal to test_expected_inspect_nolibc.json.
#[test]
fn test_inspect_static_program_matches_expected_file() {
    let output = run_orcs(&["inspect", "tests/test_fixtures/test_bin/test_nolibc_counts"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    test_assert_text_matches_file(
        &stdout,
        &test_expected_path("test_expected_inspect_nolibc.json"),
    );
}

/// orcs inspect on test_script.sh exits with 2, prints nothing on standard output, and standard error contains "script".
#[test]
fn test_inspect_script_exits_2() {
    let output = run_orcs(&["inspect", "tests/test_fixtures/test_bin/test_script.sh"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("script"), "stderr was: {stderr}");
}

/// orcs inspect on a file that does not exist exits with 2 and standard error contains the path that was given.
#[test]
fn test_inspect_missing_file_exits_2() {
    let missing = "tests/test_fixtures/test_bin/does_not_exist";
    let output = run_orcs(&["inspect", missing]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(missing), "stderr was: {stderr}");
}

/// orcs inspect on test_elf32 exits with 2 and standard error contains "not 64-bit".
#[test]
fn test_inspect_32_bit_exits_2() {
    let output = run_orcs(&["inspect", "tests/test_fixtures/test_bin/test_elf32"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("not 64-bit"), "stderr was: {stderr}");
}

/// orcs inspect with no file name exits with 2.
#[test]
fn test_inspect_without_argument_exits_2() {
    let output = run_orcs(&["inspect"]);
    assert_eq!(output.status.code(), Some(2));
}
