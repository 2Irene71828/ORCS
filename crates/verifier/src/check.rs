//! Performing the checks: each `judge_*` function looks at the machine and answers one question.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::PathBuf;

use host::cpu::read_cpu_flags;
use host::libraries::{DEFAULT_LIBRARY_DIRS, find_library, read_defined_versions};

use crate::plan::{CheckKind, PlannedCheck};
use crate::report::{CheckResult, Report, Verdict};

/// Where the facts about the machine are read from. On a real run: `/proc/cpuinfo` and the
/// default library directories. Tests and `--cpuinfo` / `--library-dir` replace them with
/// sample files.
#[derive(Debug, Clone)]
pub struct VerifyEnv {
    pub cpuinfo_path: PathBuf,
    pub library_dirs: Vec<PathBuf>,
}

impl VerifyEnv {
    /// The environment of this machine.
    ///
    /// In: nothing. Out: `cpuinfo_path` = `/proc/cpuinfo`, `library_dirs` = the 7 entries of
    /// `host::libraries::DEFAULT_LIBRARY_DIRS` as `PathBuf`, in the same order. Fails: never.
    ///
    /// How to write it:
    /// 1. Make an empty `Vec`; `for dir in DEFAULT_LIBRARY_DIRS`, push `PathBuf::from(dir)`.
    /// 2. Return `VerifyEnv { cpuinfo_path: PathBuf::from("/proc/cpuinfo"), library_dirs }`.
    pub fn system_default() -> VerifyEnv {
        todo!("write this body from the doc comment above")
    }

    /// The library directories as one text, joined with ", ", for example `/lib, /usr/lib`.
    /// Used in the action and evidence texts. Given; not a todo.
    pub fn library_dirs_text(&self) -> String {
        let mut parts = Vec::new();
        for dir in &self.library_dirs {
            parts.push(dir.display().to_string());
        }
        parts.join(", ")
    }
}

/// Is there a file with this name in the library directories?
///
/// In: the library file name and the environment.
/// Out: found at path P: `(Satisfied, "found at P")`. Not found: `(Missing, "not found in: D")`
/// with D = `env.library_dirs_text()`. Fails: never.
///
/// How to write it:
/// 1. `match find_library(name, &env.library_dirs)`.
/// 2. `Some(path)`: `(Verdict::Satisfied, format!("found at {}", path.display()))`.
/// 3. `None`: `(Verdict::Missing, format!("not found in: {}", env.library_dirs_text()))`.
pub fn judge_library(name: &str, env: &VerifyEnv) -> (Verdict, String) {
    todo!("write this body from the doc comment above")
}

/// Does the library define this version?
///
/// In: the library file name, the version name and the environment.
/// Out (P = the path where the library was found):
/// - library not found: `(Unknown, "{library} not found in the library directories, so its
///   versions cannot be read")`
/// - the file cannot be read as ELF: `(Unknown, "cannot read versions of P: {error}")`
/// - the version is in the list: `(Satisfied, "P defines {version}")`
/// - it is not: `(Missing, "P defines only: V")` with V = the versions joined with ", "; if the
///   list is empty: `(Missing, "P defines no versions")`
///
/// Fails: never (problems become Unknown).
///
/// How to write it:
/// 1. `match find_library(..)`: on `None`, `return` the Unknown tuple at once (an early return).
/// 2. `match read_defined_versions(&path)`: on `Err(error)`, `return` the Unknown tuple; `{error}`
///    inside `format!` prints the error's message.
/// 3. `versions.contains(&version.to_string())` gives Satisfied.
/// 4. Otherwise Missing: `versions.is_empty()` chooses "defines no versions", else use
///    `versions.join(", ")`.
pub fn judge_symbol_version(library: &str, version: &str, env: &VerifyEnv) -> (Verdict, String) {
    todo!("write this body from the doc comment above")
}

/// Do all CPUs of the machine have this feature?
///
/// In: the feature name, its cpuinfo flag (`None` if ORCS does not know it) and the environment.
/// Out (C = `env.cpuinfo_path.display()`):
/// - flag is `None`: `(Unknown, "no cpuinfo flag is known for {feature}")`
/// - the cpuinfo file cannot be read or has no flags line: `(Unknown, "cannot read CPU flags:
///   {error}")`
/// - the flag is in the set: `(Satisfied, "flag {flag} is present in C")`
/// - it is not: `(Missing, "flag {flag} is not present in C")`
///
/// Fails: never (problems become Unknown).
///
/// How to write it:
/// 1. `match flag`: on `None`, `return` the Unknown tuple; on `Some(flag)`, keep `flag` (a `&str`).
/// 2. `match read_cpu_flags(&env.cpuinfo_path)`: on `Err(error)`, `return` the Unknown tuple.
/// 3. `flags.contains(flag)` gives Satisfied, else Missing. C is `env.cpuinfo_path.display()`.
pub fn judge_cpu_feature(feature: &str, flag: Option<&str>, env: &VerifyEnv) -> (Verdict, String) {
    todo!("write this body from the doc comment above")
}

/// Perform one planned check.
///
/// In: the check and the environment.
/// Out: a `CheckResult` with the check's `label` and `source`, and the verdict and evidence from
/// the `judge_*` function that matches its kind. Fails: never.
/// Tip: `cpuinfo_flag` is a `&Option<String>`, but `judge_cpu_feature` wants an `Option<&str>`;
/// `cpuinfo_flag.as_deref()` converts one into the other.
///
/// How to write it:
/// 1. `match &check.kind` with one arm per `CheckKind` variant. Each arm names the fields it needs
///    (`CheckKind::Library { name } => judge_library(name, env),`) and calls its `judge_*`.
/// 2. The `match` gives the tuple; take it apart with `let (verdict, evidence) = match ...;`.
/// 3. Return `CheckResult { label: check.label.clone(), source: check.source, verdict, evidence }`
///    (`Source` is `Copy`, so it needs no `.clone()`).
pub fn run_check(check: &PlannedCheck, env: &VerifyEnv) -> CheckResult {
    todo!("write this body from the doc comment above")
}

/// Perform all planned checks.
///
/// In: the checks and the environment. Out: a `Report` with one result per check, in the same
/// order. Fails: never.
///
/// How to write it:
/// 1. Make an empty `Vec`; `for check in checks`, push `run_check(check, env)`.
/// 2. Return `Report { results }` (the field and the variable have the same name, so one word is
///    enough).
pub fn run_checks(checks: &[PlannedCheck], env: &VerifyEnv) -> Report {
    todo!("write this body from the doc comment above")
}
