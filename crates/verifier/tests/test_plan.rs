// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]
use std::path::PathBuf;

use schema::io::read_specification;
use schema::model::{CpuFeatureEntry, LibraryEntry, Source, Specification, SymbolVersionEntry};
use test_support::test_fixture_path;
use verifier::check::{VerifyEnv, run_checks};
use verifier::plan::{CheckKind, PlannedCheck, plan_checks};

/// An environment with the given library directories and cpuinfo file.
fn env_of(dirs: &[PathBuf], cpuinfo: PathBuf) -> VerifyEnv {
    VerifyEnv {
        cpuinfo_path: cpuinfo,
        library_dirs: dirs.to_vec(),
    }
}

/// The labels of a list of checks, in order.
fn labels(checks: &[PlannedCheck]) -> Vec<String> {
    let mut list = Vec::new();
    for check in checks {
        list.push(check.label.clone());
    }
    list
}

/// test_specs/test_spec_hello.json gives 4 checks with these labels, in this order: library
/// libc.so.6, symbol version GLIBC_2.2.5 of libc.so.6, symbol version GLIBC_2.34 of libc.so.6,
/// CPU feature AVX2. The first check's kind is Library { name: "libc.so.6" } and every source is
/// StaticElf.
#[test]
fn test_plan_order_and_labels() {
    todo!("write this body from the doc comment above")
}

/// With library directories dirA and dirB and cpuinfo file cpu.txt, a specification with one
/// library, one symbol version and one CPU feature gives exactly the three action texts of the
/// doc comment of plan_checks.
#[test]
fn test_plan_action_texts() {
    todo!("write this body from the doc comment above")
}

/// Specification::new("test_program") (all lists empty) gives no checks.
#[test]
fn test_plan_of_empty_specification_is_empty() {
    todo!("write this body from the doc comment above")
}

/// A CPU feature FOO with cpuinfo_flag None gives label "CPU feature FOO" and action
/// "no cpuinfo flag is known for FOO; nothing can be looked up".
#[test]
fn test_plan_for_unmapped_cpu_flag() {
    todo!("write this body from the doc comment above")
}

/// Plan test_spec_hello.json, run it against test_lib_old and test_cpuinfo_avx2.txt: the
/// results have the same labels as the plan, in the same order.
#[test]
fn test_run_checks_keeps_plan_order() {
    todo!("write this body from the doc comment above")
}
