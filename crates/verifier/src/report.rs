//! Verdicts and the report that collects them.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use schema::model::Source;

/// The answer to one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The question was answered and the machine has what the entry needs.
    Satisfied,
    /// The question was answered and the machine does not have it.
    Missing,
    /// The question could not be answered (a file could not be read, or ORCS does not know how
    /// to test this entry). Unknown is never turned into Satisfied or Missing.
    Unknown,
}

impl Verdict {
    /// The word printed for this verdict.
    ///
    /// In: nothing. Out: `"Satisfied"`, `"Missing"` or `"Unknown"`. Fails: never.
    ///
    /// How to write it:
    /// 1. `match self` with one arm per variant (`Verdict::Satisfied => "Satisfied",` and so on).
    /// 2. Spell the words exactly as above: `render_report` prints them and the expected files
    ///    compare them letter by letter.
    pub fn as_str(&self) -> &'static str {
        todo!("write this body from the doc comment above")
    }
}

/// The result of one check: which entry, where it came from, the verdict, and the evidence (one
/// sentence saying what was looked at and what was found).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub label: String,
    pub source: Source,
    pub verdict: Verdict,
    pub evidence: String,
}

/// All results of one `orcs verify` run, in the order of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub results: Vec<CheckResult>,
}

impl Report {
    /// Count the results with one verdict.
    ///
    /// In: the verdict to count. Out: how many results have it. Fails: never.
    ///
    /// How to write it:
    /// 1. Start a counter: `let mut total = 0;`.
    /// 2. `for result in &self.results`: if `result.verdict == verdict`, add 1 (`==` works because
    ///    `Verdict` derives `PartialEq`).
    /// 3. Return `total`.
    pub fn count(&self, verdict: Verdict) -> usize {
        todo!("write this body from the doc comment above")
    }

    /// Is at least one result Missing?
    ///
    /// In: nothing. Out: `true` if at least one verdict is Missing. Fails: never.
    ///
    /// How to write it:
    /// 1. Reuse `count`: the answer is `self.count(Verdict::Missing) > 0`. One line.
    pub fn has_missing(&self) -> bool {
        todo!("write this body from the doc comment above")
    }

    /// Is at least one result Unknown?
    ///
    /// In: nothing. Out: `true` if at least one verdict is Unknown. Fails: never.
    ///
    /// How to write it:
    /// 1. Same as `has_missing`, with `Verdict::Unknown`. One line.
    pub fn has_unknown(&self) -> bool {
        todo!("write this body from the doc comment above")
    }
}
