//! The two assertions a contract's own tests would use.

mod common;

#[test]
fn a_tied_call_passes_both() {
    let report = common::deposit(common::tied, 100)
        .invariant("backed", common::backed)
        .run()
        .unwrap();
    report.assert_no_stray_auth();
    report.assert_unbroken();
}

#[test]
#[should_panic(expected = "not shown to be tied")]
fn a_harmless_detached_call_fails_the_strict_assertion() {
    common::deposit(common::loose, 100)
        .run()
        .unwrap()
        .assert_no_stray_auth();
}

#[test]
fn a_harmless_detached_call_passes_the_loose_assertion() {
    common::deposit(common::loose, 100)
        .invariant("true", |_, _| true)
        .run()
        .unwrap()
        .assert_unbroken();
}

#[test]
#[should_panic(expected = "break an invariant")]
fn a_broken_invariant_fails_the_loose_assertion() {
    common::deposit(common::loose, 100)
        .invariant("backed", common::backed)
        .run()
        .unwrap()
        .assert_unbroken();
}

#[test]
fn a_named_function_may_be_stray() {
    common::deposit(common::loose, 100)
        .run()
        .unwrap()
        .assert_no_stray_auth_except(&["transfer"]);
}

#[test]
#[should_panic(expected = "not shown to be tied")]
fn naming_another_function_does_not_help() {
    common::deposit(common::loose, 100)
        .run()
        .unwrap()
        .assert_no_stray_auth_except(&["claim"]);
}

#[test]
#[should_panic(expected = "not shown to be tied")]
fn a_named_function_must_still_keep_the_invariants() {
    common::deposit(common::loose, 100)
        .invariant("backed", common::backed)
        .run()
        .unwrap()
        .assert_no_stray_auth_except(&["transfer"]);
}
