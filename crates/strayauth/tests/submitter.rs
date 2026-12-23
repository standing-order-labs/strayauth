//! A person who submits the transaction themselves leaves nothing for others to take.

mod common;

use soroban_sdk::{testutils::Address as _, vec, Address, IntoVal};
use strayauth::{Call, Probe, Verdict};

#[test]
fn the_submitters_own_entry_is_covered() {
    let report = common::deposit(common::loose, 100)
        .submitted_by(|s| s.user.clone())
        .run()
        .unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Covered);
    report.assert_no_stray_auth();
}

#[test]
fn naming_someone_else_changes_nothing() {
    let report = common::deposit(common::loose, 100)
        .submitted_by(|s| s.token.clone())
        .run()
        .unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
}

#[test]
fn only_the_submitter_is_covered_when_two_people_sign() {
    let report = Probe::new(
        |env| {
            let people = [Address::generate(env), Address::generate(env)];
            (
                env.register(batcher::Batcher, ()),
                env.register(rewards::Rewards, ()),
                people,
            )
        },
        |env, (batcher, rewards, [a, b])| {
            let claimers = vec![env, a.clone(), b.clone()];
            Call::new(
                env,
                batcher,
                "claim_many",
                (rewards, claimers).into_val(env),
            )
            .unwrap()
        },
    )
    .submitted_by(|(_, _, [a, _])| a.clone())
    .run()
    .unwrap();
    let verdicts: Vec<_> = report.findings.iter().map(|f| f.verdict.clone()).collect();
    assert_eq!(verdicts, [Verdict::Covered, Verdict::Detached]);
}
