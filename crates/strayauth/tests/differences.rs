//! Without any invariant, the report still says what the whole call would have written.

mod common;

use strayauth::Kind;

#[test]
fn the_missing_shares_are_named_without_an_invariant() {
    let report = common::deposit(common::loose, 100).run().unwrap();
    let differences = &report.findings[0].differences;
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert_eq!(differences[0].kind, Kind::Missing);
    let text = report.to_string();
    assert!(
        text.contains("never written: ") && text.contains(" Shares("),
        "{text}"
    );
}

#[test]
fn a_tied_call_has_no_differences() {
    let report = common::deposit(common::tied, 100).run().unwrap();
    assert!(report.findings[0].differences.is_empty());
}
