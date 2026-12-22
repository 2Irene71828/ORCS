//! Turning plans and reports into the text that `orcs verify` prints. Every line ends with `\n`.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use verifier::plan::PlannedCheck;
use verifier::report::{Report, Verdict};

/// The text printed by `orcs verify --dry-run`.
///
/// In: the executable name from the specification and the planned checks.
/// Out: the first line is `ORCS verify --dry-run for {executable}: {n} checks planned, none
/// performed.` (n = number of checks); if n is 0 that is the whole text. Otherwise a blank line
/// follows, then one line per check: `{i}. {label} [{source}]: {action}` with i counting from 1
/// and source from `Source::as_str`. Fails: never.
///
/// How to write it:
/// 1. `let mut text = format!("... {} checks planned, none performed.\n", checks.len());`.
/// 2. If `checks.is_empty()`, return `text`.
/// 3. Else `text.push('\n')`, then `for (index, check) in checks.iter().enumerate()`: `enumerate`
///    gives each item with its position counted from 0, so print `index + 1`.
/// 4. Add each line with `text.push_str(&format!(..))`, source from `check.source.as_str()`, ending
///    in `\n`. Return `text`.
pub fn render_plan(executable: &str, checks: &[PlannedCheck]) -> String {
    todo!("write this body from the doc comment above")
}

/// The text printed by `orcs verify`.
///
/// In: the executable name from the specification and the report.
/// Out: `ORCS verify for {executable}`, a blank line, then for each result two lines:
/// `[{verdict}] {label} [{source}]` and `    evidence: {evidence}` (four spaces). Then a blank
/// line, `Summary: {a} Satisfied, {b} Missing, {c} Unknown.` and the line `ORCS reports what was
/// observed and what was tested. It does not say whether the program will run.` Fails: never.
///
/// How to write it:
/// 1. Start with `format!("ORCS verify for {executable}\n\n")`.
/// 2. `for result in &report.results`: push the two lines (`result.verdict.as_str()`,
///    `result.source.as_str()`; the evidence line starts with four spaces).
/// 3. Push `\nSummary: ...` with `report.count(Verdict::Satisfied)` and the other two counts.
/// 4. Push the last sentence ending in `\n`, return `text`. Compare with
///    `tests/test_regression/test_expected_verify_hello_old.txt`.
pub fn render_report(executable: &str, report: &Report) -> String {
    todo!("write this body from the doc comment above")
}
