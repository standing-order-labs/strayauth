//! Compare what the whole call writes with what a detached part writes.

use crate::probe::short;
use soroban_sdk::{
    xdr::{LedgerEntryData, LedgerKey, ScAddress, ScVal},
    Env,
};
use std::collections::{BTreeMap, BTreeSet};

/// How a ledger entry ends up differently when only part of the call is submitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The whole call writes this entry. The detached part does not.
    Missing,
    /// The detached part writes this entry. The whole call does not.
    Extra,
    /// Both write this entry, with different values.
    Changed,
}

/// One ledger entry that ends up differently.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Which entry.
    pub key: LedgerKey,
    /// How it differs.
    pub kind: Kind,
}

/// The value written to each entry, or `None` when it was deleted.
pub(crate) type Writes = BTreeMap<LedgerKey, Option<LedgerEntryData>>;
/// Every entry the host has seen, or `None` where it found or left nothing.
pub(crate) type State = BTreeMap<LedgerKey, Option<LedgerEntryData>>;

pub(crate) fn read(env: &Env) -> State {
    let saved = env.to_ledger_snapshot().ledger_entries.into_iter();
    let mut state: State = saved
        .map(|(key, (entry, _))| (*key, Some(entry.data)))
        .collect();
    for (key, found) in env.host().get_stored_entries().unwrap_or_default() {
        state.insert((*key).clone(), found.map(|(entry, _)| entry.data.clone()));
    }
    state.retain(|key, _| !is_nonce(key));
    state
}

/// The first entry that is not the same in both states.
pub(crate) fn first_difference(first: &State, second: &State) -> Option<String> {
    let mut keys = first.keys().chain(second.keys());
    keys.find(|key| first.get(key) != second.get(key))
        .map(describe)
}

/// Every replay spends a nonce. That is bookkeeping, not an effect of the call.
fn is_nonce(key: &LedgerKey) -> bool {
    matches!(key, LedgerKey::ContractData(data) if matches!(data.key, ScVal::LedgerKeyNonce(_)))
}

/// Entries whose value changed between two states. Lifetime extensions alone are not changes.
///
/// With an on-demand source, an entry first appears in the state when something reads it.
/// `original` says what such an entry held on the ledger, so that reading is not taken for
/// writing.
pub(crate) fn writes(
    before: &State,
    after: &State,
    original: impl Fn(&LedgerKey) -> Option<LedgerEntryData>,
) -> Writes {
    after
        .iter()
        .filter(|(key, value)| match before.get(key) {
            Some(old) => old != *value,
            None => original(key) != **value,
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

pub(crate) fn differences(whole: &Writes, part: &Writes) -> std::vec::Vec<Difference> {
    let keys: BTreeSet<&LedgerKey> = whole.keys().chain(part.keys()).collect();
    keys.into_iter()
        .filter_map(|key| {
            let kind = match (whole.get(key), part.get(key)) {
                (Some(a), Some(b)) if a == b => return None,
                (Some(_), Some(_)) => Kind::Changed,
                (Some(_), None) => Kind::Missing,
                (None, _) => Kind::Extra,
            };
            Some(Difference {
                key: key.clone(),
                kind,
            })
        })
        .collect()
}

impl Difference {
    /// A short name for the entry, such as `CAAA…ITA4 Shares(CAAA…D2KM)`.
    pub fn entry(&self) -> String {
        describe(&self.key)
    }
}

impl std::fmt::Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let entry = self.entry();
        match self.kind {
            Kind::Missing => write!(f, "never written: {entry}"),
            Kind::Extra => write!(f, "written only by the replay: {entry}"),
            Kind::Changed => write!(f, "written with another value: {entry}"),
        }
    }
}

fn describe(key: &LedgerKey) -> String {
    match key {
        LedgerKey::ContractData(data) => {
            format!("{} {}", short(&data.contract), value(&data.key))
        }
        LedgerKey::Account(account) => {
            format!(
                "account {}",
                short(&ScAddress::Account(account.account_id.clone()))
            )
        }
        LedgerKey::Trustline(line) => {
            format!(
                "trustline of {}",
                short(&ScAddress::Account(line.account_id.clone()))
            )
        }
        LedgerKey::ContractCode(_) => "contract code".to_string(),
        other => other.name().to_string(),
    }
}

/// A storage key the way its author wrote it: `Shares(CAAA…D2KM)`.
fn value(v: &ScVal) -> String {
    match v {
        ScVal::Symbol(s) => s.0.to_utf8_string_lossy(),
        ScVal::String(s) => format!("{:?}", s.0.to_utf8_string_lossy()),
        ScVal::Address(a) => short(a),
        ScVal::Bool(b) => b.to_string(),
        ScVal::U32(n) => n.to_string(),
        ScVal::I32(n) => n.to_string(),
        ScVal::U64(n) => n.to_string(),
        ScVal::I64(n) => n.to_string(),
        ScVal::LedgerKeyContractInstance => "instance storage".to_string(),
        ScVal::Vec(Some(items)) => {
            let rest = |from: usize| {
                items
                    .iter()
                    .skip(from)
                    .map(value)
                    .collect::<std::vec::Vec<_>>()
                    .join(", ")
            };
            match items.first() {
                Some(ScVal::Symbol(name)) if items.len() > 1 => {
                    format!("{}({})", name.0.to_utf8_string_lossy(), rest(1))
                }
                Some(ScVal::Symbol(name)) => name.0.to_utf8_string_lossy(),
                _ => format!("[{}]", rest(0)),
            }
        }
        other => other.name().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::xdr::{
        ContractDataDurability, ContractDataEntry, ContractId, ExtensionPoint, Hash,
        LedgerKeyContractData, ScSymbol,
    };

    fn symbol(name: &str) -> ScVal {
        ScVal::Symbol(ScSymbol(name.try_into().unwrap()))
    }

    fn key(k: ScVal) -> LedgerKey {
        LedgerKey::ContractData(LedgerKeyContractData {
            contract: ScAddress::Contract(ContractId(Hash([1; 32]))),
            key: k,
            durability: ContractDataDurability::Persistent,
        })
    }

    fn state(items: &[(&str, u32)]) -> State {
        let entry = |name: &str, n: u32| {
            LedgerEntryData::ContractData(ContractDataEntry {
                ext: ExtensionPoint::V0,
                contract: ScAddress::Contract(ContractId(Hash([1; 32]))),
                key: symbol(name),
                durability: ContractDataDurability::Persistent,
                val: ScVal::U32(n),
            })
        };
        items
            .iter()
            .map(|(name, n)| (key(symbol(name)), Some(entry(name, *n))))
            .collect()
    }

    fn nothing(_: &LedgerKey) -> Option<LedgerEntryData> {
        None
    }

    #[test]
    fn only_changed_entries_are_writes() {
        let mut after = state(&[("a", 1), ("b", 2)]);
        after.insert(key(symbol("c")), None);
        let found = writes(&state(&[("a", 1), ("b", 1), ("c", 1)]), &after, nothing);
        assert_eq!(found.len(), 2);
        assert_eq!(found[&key(symbol("c"))], None, "a deletion is a write");
    }

    #[test]
    fn an_entry_that_was_only_loaded_is_not_a_write() {
        let ledger = state(&[("read", 1), ("written", 1), ("deleted", 1)]);
        let mut after = state(&[("read", 1), ("written", 2)]);
        after.insert(key(symbol("deleted")), None);
        after.insert(key(symbol("looked for")), None);
        let found = writes(&state(&[]), &after, |key| {
            ledger.get(key).cloned().flatten()
        });
        let names: std::vec::Vec<_> = found.keys().cloned().collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&key(symbol("written"))));
        assert!(names.contains(&key(symbol("deleted"))));
    }

    #[test]
    fn every_kind_of_difference_is_found_and_equal_writes_are_not() {
        let start = state(&[]);
        let whole = writes(
            &start,
            &state(&[("same", 1), ("changed", 1), ("missing", 1)]),
            nothing,
        );
        let part = writes(
            &start,
            &state(&[("same", 1), ("changed", 2), ("extra", 1)]),
            nothing,
        );
        let kinds: BTreeMap<String, Kind> = differences(&whole, &part)
            .into_iter()
            .map(|d| (describe(&d.key), d.kind))
            .collect();
        assert_eq!(kinds.len(), 3);
        let of = |name: &str| *kinds.iter().find(|(k, _)| k.ends_with(name)).unwrap().1;
        assert_eq!(of("changed"), Kind::Changed);
        assert_eq!(of("missing"), Kind::Missing);
        assert_eq!(of("extra"), Kind::Extra);
    }

    #[test]
    fn storage_keys_read_like_the_source() {
        let pair = ScVal::Vec(Some(
            vec![symbol("Order"), ScVal::U64(7)].try_into().unwrap(),
        ));
        let unit = ScVal::Vec(Some(vec![symbol("Shop")].try_into().unwrap()));
        let list = ScVal::Vec(Some(
            vec![ScVal::U32(1), ScVal::Bool(true)].try_into().unwrap(),
        ));
        assert_eq!(value(&pair), "Order(7)");
        assert_eq!(value(&unit), "Shop");
        assert_eq!(value(&list), "[1, true]");
        assert_eq!(value(&ScVal::LedgerKeyContractInstance), "instance storage");
    }
}
