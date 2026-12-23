//! Recording: which entries a call needs, and how they are classified.

mod common;

use strayauth::{ProbeError, Tie};

#[test]
fn the_tied_vault_needs_one_entry_that_starts_at_deposit() {
    let (call, entries) = common::deposit(common::tied, 100).record().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].tie(&call), Tie::Tied);
    assert_eq!(entries[0].invocation.sub_invocations.len(), 1);
}

#[test]
fn the_loose_vault_needs_one_entry_that_starts_at_transfer() {
    let (call, entries) = common::deposit(common::loose, 100).record().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].tie(&call), Tie::Stray);
    assert_eq!(entries[0].root().unwrap().function(), "transfer");
}

#[test]
fn a_call_that_fails_is_an_error_and_names_the_contract_code() {
    let error = common::deposit(common::tied, 0).record().unwrap_err();
    let ProbeError::CallFailed(why) = error else {
        panic!("unexpected error: {error}")
    };
    assert!(why.contains('1'), "expected contract error 1, got: {why}");
}

#[test]
fn recording_twice_gives_the_same_entries() {
    let probe = common::deposit(common::loose, 100);
    assert_eq!(probe.record().unwrap(), probe.record().unwrap());
}
