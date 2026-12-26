//! The headline test: the whole static pipeline, from a real executable to verdicts, using the
//! crates directly (no `orcs` program).
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::PathBuf;

use elf::needed::needed_libraries;
use elf::validate::read_elf_file;
use elf::versions::required_symbol_versions;
use schema::model::Specification;
use test_support::test_fixture_path;
use verifier::check::{VerifyEnv, run_checks};
use verifier::plan::plan_checks;
use verifier::report::{Report, Verdict};

/// Read test_bin/<program>, build its specification from `needed_libraries` and
/// `required_symbol_versions`, then plan and run the checks with test_sysfiles/<lib_dir> as the
/// only library directory and test_sysfiles/test_cpuinfo_avx2.txt as cpuinfo.
fn verify_program(program: &str, lib_dir: &str) -> Report {
    todo!("write this body from the doc comment above")
}

/// The verdict of the result with this label; panics if there is none.
fn verdict_of(report: &Report, label: &str) -> Verdict {
    for result in &report.results {
        if result.label == label {
            return result.verdict;
        }
    }
    panic!("no result with label {label}");
}

/// test_hello_dynamic against test_lib_old: library libc.so.6 Satisfied, GLIBC_2.2.5 Satisfied,
/// GLIBC_2.34 Missing, and has_missing() is true.
#[test]
fn test_old_libc_reports_missing_symbol_version() {
    todo!("write this body from the doc comment above")
}

/// test_hello_dynamic against test_lib_new: no result is Missing and none is Unknown.
#[test]
fn test_new_libc_satisfies_everything() {
    todo!("write this body from the doc comment above")
}

/// test_two_libs (needs libc.so.6 and libm.so.6) against test_lib_old: the result for
/// "library libm.so.6" is Missing.
#[test]
fn test_missing_library_is_missing() {
    todo!("write this body from the doc comment above")
}
