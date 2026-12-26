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
    assert_eq!(Verdict::Satisfied.as_str(), "Satisfied");
    assert_eq!(Verdict::Missing.as_str(), "Missing");
    assert_eq!(Verdict::Unknown.as_str(), "Unknown");
}

/// A report with Satisfied, Missing, Satisfied, Unknown counts 2 Satisfied, 1 Missing, 1 Unknown.
#[test]
fn test_count_by_verdict() {
    let report = report_of(&[
        Verdict::Satisfied,
        Verdict::Missing,
        Verdict::Satisfied,
        Verdict::Unknown,
    ]);
    assert_eq!(report.count(Verdict::Satisfied), 2);
    assert_eq!(report.count(Verdict::Missing), 1);
    assert_eq!(report.count(Verdict::Unknown), 1);
}

/// Satisfied, Missing gives has_missing() == true.
#[test]
fn test_has_missing_true_when_one_is_missing() {
    assert!(report_of(&[Verdict::Satisfied, Verdict::Missing]).has_missing());
}

/// Satisfied, Unknown gives has_missing() == false; so does an empty report.
#[test]
fn test_has_missing_false_for_satisfied_and_unknown() {
    assert!(!report_of(&[Verdict::Satisfied, Verdict::Unknown]).has_missing());
    assert!(!report_of(&[]).has_missing());
}

/// Satisfied, Unknown gives has_unknown() == true.
#[test]
fn test_has_unknown_true_when_one_is_unknown() {
    assert!(report_of(&[Verdict::Satisfied, Verdict::Unknown]).has_unknown());
}

/// Satisfied, Missing gives has_unknown() == false; so does an empty report.
#[test]
fn test_has_unknown_false_for_satisfied_and_missing() {
    assert!(!report_of(&[Verdict::Satisfied, Verdict::Missing]).has_unknown());
    assert!(!report_of(&[]).has_unknown());
}
