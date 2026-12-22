//! How a command ended, as the exit code of `orcs`. Errors are not here: they always give 2.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

/// The result of a command that ran to the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing to report: every verdict is Satisfied, or the command does not judge anything
    /// (`inspect`, `verify --dry-run`).
    Clean,
    /// At least one verdict is Missing.
    Missing,
    /// No verdict is Missing, but at least one is Unknown.
    Unknown,
}

impl Outcome {
    /// The exit code for this outcome.
    ///
    /// In: nothing. Out: Clean 0, Missing 1, Unknown 3 (2 is kept for errors). Fails: never.
    ///
    /// How to write it:
    /// 1. `match self` with three arms: `Outcome::Clean => 0`, `Outcome::Missing => 1`,
    ///    `Outcome::Unknown => 3`.
    pub fn code(&self) -> u8 {
        todo!("write this body from the doc comment above")
    }
}
