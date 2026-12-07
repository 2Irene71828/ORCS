// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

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
    todo!("write this body from the doc comment above")
}

/// orcs inspect on test_nolibc_counts exits with 0 and prints text equal to test_expected_inspect_nolibc.json.
#[test]
fn test_inspect_static_program_matches_expected_file() {
    todo!("write this body from the doc comment above")
}

/// orcs inspect on test_script.sh exits with 2, prints nothing on standard output, and standard error contains "script".
#[test]
fn test_inspect_script_exits_2() {
    todo!("write this body from the doc comment above")
}

/// orcs inspect on a file that does not exist exits with 2 and standard error contains the path that was given.
#[test]
fn test_inspect_missing_file_exits_2() {
    todo!("write this body from the doc comment above")
}

/// orcs inspect on test_elf32 exits with 2 and standard error contains "not 64-bit".
#[test]
fn test_inspect_32_bit_exits_2() {
    todo!("write this body from the doc comment above")
}

/// orcs inspect with no file name exits with 2.
#[test]
fn test_inspect_without_argument_exits_2() {
    todo!("write this body from the doc comment above")
}
