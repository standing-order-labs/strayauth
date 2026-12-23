//! Machine-readable reports. The format is described in docs/reference/json.md.

use crate::{entries::Attached, tx::ContractTx};
use serde_json::{json, Value};
use soroban_sdk::xdr::ScAddress;
use strayauth::{Call, Finding, Kind, Report, Tie, Verdict};

/// Raised when a field is removed or changes meaning. Adding a field does not raise it.
const VERSION: u32 = 1;

fn address(address: &ScAddress) -> String {
    address.to_string()
}

fn call(call: &Call) -> Value {
    json!({ "contract": address(&call.as_xdr().contract_address), "function": call.function() })
}

/// The report of `strayauth replay`.
pub fn replay(tx: &ContractTx, report: &Report) -> Value {
    json!({
        "version": VERSION,
        "call": call(&report.call),
        "source": address(&tx.source),
        "findings": report.findings.iter().map(finding).collect::<Vec<_>>(),
    })
}

fn finding(finding: &Finding) -> Value {
    let (verdict, reason) = match &finding.verdict {
        Verdict::Tied => ("tied", None),
        Verdict::Covered => ("covered", None),
        Verdict::Refused(why) => ("refused", Some(why.clone())),
        Verdict::Detached => ("detached", None),
        Verdict::Broken(names) => ("broken", Some(names.join(", "))),
        Verdict::Skipped(why) => ("skipped", Some(why.to_string())),
    };
    let differences = finding.differences.iter().map(|difference| {
        let kind = match difference.kind {
            Kind::Missing => "missing",
            Kind::Extra => "extra",
            Kind::Changed => "changed",
        };
        json!({ "kind": kind, "entry": difference.entry() })
    });
    json!({
        "authorizer": address(&finding.entry.authorizer),
        "root": finding.entry.root().as_ref().map(call),
        "verdict": verdict,
        "reason": reason,
        "after": finding.after,
        "differences": differences.collect::<Vec<_>>(),
        "callStillWorks": finding.call_still_works,
    })
}

/// The report of `strayauth entries`.
pub fn entries(tx: &ContractTx, attached: &[Attached]) -> Value {
    let entry = |entry: &Attached| {
        json!({
            "authorizer": address(&entry.authorizer),
            "root": entry.root.as_ref().map(call),
            "expires": entry.expires,
            "coveredBySource": entry.by_source,
            "tie": match entry.tie {
                Tie::Tied => "tied",
                Tie::Stray => "stray",
                Tie::Creation => "creation",
            },
            "exposed": entry.is_exposed(),
        })
    };
    json!({
        "version": VERSION,
        "call": call(&tx.call),
        "source": address(&tx.source),
        "entries": attached.iter().map(entry).collect::<Vec<_>>(),
    })
}
