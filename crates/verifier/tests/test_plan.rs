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
    let spec = read_specification(&test_fixture_path("test_specs/test_spec_hello.json")).unwrap();
    let env = env_of(&[PathBuf::from("dirA")], PathBuf::from("cpu.txt"));
    let checks = plan_checks(&spec, &env);
    assert_eq!(
        labels(&checks),
        [
            "library libc.so.6",
            "symbol version GLIBC_2.2.5 of libc.so.6",
            "symbol version GLIBC_2.34 of libc.so.6",
            "CPU feature AVX2",
        ]
    );
    assert_eq!(
        checks[0].kind,
        CheckKind::Library {
            name: "libc.so.6".to_string()
        }
    );
    for check in &checks {
        assert_eq!(check.source, Source::StaticElf);
    }
}

/// With library directories dirA and dirB and cpuinfo file cpu.txt, a specification with one
/// library, one symbol version and one CPU feature gives exactly the three action texts of the
/// doc comment of plan_checks.
#[test]
fn test_plan_action_texts() {
    let mut spec = Specification::new("test_program");
    spec.libraries.push(LibraryEntry {
        name: "libc.so.6".to_string(),
        source: Source::StaticElf,
    });
    spec.symbol_versions.push(SymbolVersionEntry {
        library: "libc.so.6".to_string(),
        version: "GLIBC_2.34".to_string(),
        source: Source::StaticElf,
    });
    spec.cpu_features.push(CpuFeatureEntry {
        feature: "AVX2".to_string(),
        cpuinfo_flag: Some("avx2".to_string()),
        source: Source::StaticElf,
    });
    let env = env_of(
        &[PathBuf::from("dirA"), PathBuf::from("dirB")],
        PathBuf::from("cpu.txt"),
    );
    let checks = plan_checks(&spec, &env);
    assert_eq!(checks.len(), 3);
    assert_eq!(
        checks[0].action,
        "look for the file libc.so.6 in: dirA, dirB"
    );
    assert_eq!(
        checks[1].action,
        "find libc.so.6 in the library directories, read the versions it defines, look for GLIBC_2.34"
    );
    assert_eq!(
        checks[2].action,
        "look for the flag avx2 in the flags lines of cpu.txt"
    );
}

/// Specification::new("test_program") (all lists empty) gives no checks.
#[test]
fn test_plan_of_empty_specification_is_empty() {
    let env = env_of(&[PathBuf::from("dirA")], PathBuf::from("cpu.txt"));
    assert!(plan_checks(&Specification::new("test_program"), &env).is_empty());
}

/// A CPU feature FOO with cpuinfo_flag None gives label "CPU feature FOO" and action
/// "no cpuinfo flag is known for FOO; nothing can be looked up".
#[test]
fn test_plan_for_unmapped_cpu_flag() {
    let mut spec = Specification::new("test_program");
    spec.cpu_features.push(CpuFeatureEntry {
        feature: "FOO".to_string(),
        cpuinfo_flag: None,
        source: Source::StaticElf,
    });
    let env = env_of(&[PathBuf::from("dirA")], PathBuf::from("cpu.txt"));
    let checks = plan_checks(&spec, &env);
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].label, "CPU feature FOO");
    assert_eq!(
        checks[0].action,
        "no cpuinfo flag is known for FOO; nothing can be looked up"
    );
}

/// Plan test_spec_hello.json, run it against test_lib_old and test_cpuinfo_avx2.txt: the
/// results have the same labels as the plan, in the same order.
#[test]
fn test_run_checks_keeps_plan_order() {
    let spec = read_specification(&test_fixture_path("test_specs/test_spec_hello.json")).unwrap();
    let env = env_of(
        &[test_fixture_path("test_sysfiles/test_lib_old")],
        test_fixture_path("test_sysfiles/test_cpuinfo_avx2.txt"),
    );
    let checks = plan_checks(&spec, &env);
    let report = run_checks(&checks, &env);
    let mut result_labels = Vec::new();
    for result in &report.results {
        result_labels.push(result.label.clone());
    }
    assert_eq!(result_labels, labels(&checks));
}
