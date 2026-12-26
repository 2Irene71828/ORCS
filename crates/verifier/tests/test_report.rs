// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]
use schema::model::Source;
use verifier::report::{CheckResult, Report, Verdict};

/// A report with one result per verdict given, in that order.
fn report_of(verdicts: &[Verdict]) -> Report {
    let mut results = Vec::new();
    for verdict in verdicts {
        results.push(CheckResult {
            label: "test label".to_string(),
            source: Source::StaticElf,
            verdict: *verdict,
            evidence: "test evidence".to_string(),
        });
    }
    Report { results }
}

/// The three verdicts print as "Satisfied", "Missing" and "Unknown".
#[test]
fn test_verdict_as_str() {
    todo!("write this body from the doc comment above")
}

/// A report with Satisfied, Missing, Satisfied, Unknown counts 2 Satisfied, 1 Missing, 1 Unknown.
#[test]
fn test_count_by_verdict() {
    todo!("write this body from the doc comment above")
}

/// Satisfied, Missing gives has_missing() == true.
#[test]
fn test_has_missing_true_when_one_is_missing() {
    todo!("write this body from the doc comment above")
}

/// Satisfied, Unknown gives has_missing() == false; so does an empty report.
#[test]
fn test_has_missing_false_for_satisfied_and_unknown() {
    todo!("write this body from the doc comment above")
}

/// Satisfied, Unknown gives has_unknown() == true.
#[test]
fn test_has_unknown_true_when_one_is_unknown() {
    todo!("write this body from the doc comment above")
}

/// Satisfied, Missing gives has_unknown() == false; so does an empty report.
#[test]
fn test_has_unknown_false_for_satisfied_and_missing() {
    todo!("write this body from the doc comment above")
}
