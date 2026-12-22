//! The list of checks for a specification, built without touching the machine.
//! `orcs verify --dry-run` prints this list and stops.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use schema::model::{Source, Specification};

use crate::check::VerifyEnv;

/// What one check asks about. Week 5 adds a `Syscall` kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckKind {
    /// Is there a file with this name in the library directories?
    Library { name: String },
    /// Does that library define this version?
    SymbolVersion { library: String, version: String },
    /// Do all CPUs of the machine have this feature? `cpuinfo_flag` is the word to look for in
    /// the flags lines; `None` means ORCS does not know that word.
    CpuFeature {
        feature: String,
        cpuinfo_flag: Option<String>,
    },
}

/// One check that will be performed: what it asks, where the entry came from, a short name
/// (`label`) and a sentence saying what will be done (`action`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedCheck {
    pub kind: CheckKind,
    pub source: Source,
    pub label: String,
    pub action: String,
}

/// List the checks for a specification. Nothing is read from the machine.
///
/// In: the specification and the environment (which directories and which cpuinfo file will be
/// used; they appear in the action texts).
/// Out: one check per entry, in this order: all libraries, then all symbol versions, then all
/// CPU features, each group in the order of the specification. `source` is copied from the
/// entry. With D = the library directories joined with ", " (each written with `.display()`)
/// and C = `env.cpuinfo_path.display()`:
/// - Library: label `library libc.so.6`, action `look for the file libc.so.6 in: D`
/// - SymbolVersion: label `symbol version GLIBC_2.34 of libc.so.6`, action `find libc.so.6 in
///   the library directories, read the versions it defines, look for GLIBC_2.34`
/// - CpuFeature with a flag: label `CPU feature AVX2`, action `look for the flag avx2 in the
///   flags lines of C`
/// - CpuFeature without a flag: label `CPU feature FOO`, action `no cpuinfo flag is known for
///   FOO; nothing can be looked up`
///
/// The `syscalls` entries are not checked yet (Week 5). Fails: never.
///
/// How to write it:
/// 1. `let mut checks = Vec::new();` and compute D once: `let dirs = env.library_dirs_text();`.
/// 2. Three `for` loops, in this order: `&spec.libraries`, `&spec.symbol_versions`,
///    `&spec.cpu_features`. Each pushes one `PlannedCheck` with the fields `kind`, `source` (=
///    `entry.source`), `label` and `action`.
/// 3. Build `label` and `action` with `format!`, copying the texts listed above exactly. Copy a
///    `String` out of an entry with `.clone()` (for example `name: entry.name.clone()`).
/// 4. For a CPU feature, `match &entry.cpuinfo_flag` (`Some(flag)` / `None`) to choose between the
///    two action texts. Return `checks`.
pub fn plan_checks(spec: &Specification, env: &VerifyEnv) -> Vec<PlannedCheck> {
    todo!("write this body from the doc comment above")
}
