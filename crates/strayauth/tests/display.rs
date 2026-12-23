//! The printed report is what people read first, so its wording is tested.

mod common;

#[test]
fn a_broken_finding_names_the_call_the_rule_and_the_numbers() {
    let text = common::deposit(common::loose, 100)
        .invariant("tokens held equal shares issued", common::backed)
        .watch("user tokens", |env, s| {
            common::balance(env, &s.token, &s.user)
        })
        .run()
        .unwrap()
        .to_string();
    for expected in [
        ".deposit\n",
        "  BROKEN   ",
        ".transfer; submitted alone it breaks:",
        "tokens held equal shares issued",
        "user tokens: 1000 before, 900 as intended, 900 after the replay",
        "the call the user signed for no longer works",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
}

#[test]
fn a_tied_call_reads_as_ok() {
    let text = common::deposit(common::tied, 100)
        .run()
        .unwrap()
        .to_string();
    assert!(text.contains("  ok       "), "{text}");
    assert!(
        !text.contains("DETACHED") && !text.contains("BROKEN"),
        "{text}"
    );
}

#[test]
fn addresses_are_shortened() {
    let report = common::deposit(common::tied, 100).run().unwrap();
    let full = report.findings[0].entry.authorizer.to_string();
    let text = report.to_string();
    assert!(!text.contains(&full));
    assert!(text.contains(&full[..4]));
}
