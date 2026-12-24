//! Reports as Markdown tables, for a pull request or a CI job summary.

use crate::{
    entries::{describe, Attached},
    tx::ContractTx,
};
use strayauth::{Finding, Report, Verdict};

/// The report of `strayauth replay`.
pub fn replay(tx: &ContractTx, report: &Report) -> String {
    let rows = report.findings.iter().map(|finding| {
        let (mark, result) = result(finding);
        [
            mark.to_string(),
            finding.entry.authorizer.to_string(),
            finding.root_label(),
            result,
        ]
    });
    table(tx, rows, "Result when submitted alone")
}

/// The report of `strayauth entries`.
pub fn entries(tx: &ContractTx, attached: &[Attached]) -> String {
    let rows = attached.iter().map(|entry| {
        let mark = if entry.is_exposed() { "❌" } else { "✅" };
        let root = entry.root.as_ref().map(|call| call.function());
        [
            mark.to_string(),
            entry.authorizer.to_string(),
            root.unwrap_or_else(|| "contract creation".to_string()),
            describe(entry).to_string(),
        ]
    });
    table(tx, rows, "What it is")
}

fn result(finding: &Finding) -> (&'static str, String) {
    let (mark, mut text) = match &finding.verdict {
        Verdict::Tied => ("✅", "is the call itself".to_string()),
        Verdict::Covered => ("✅", "its signer submits the transaction".to_string()),
        Verdict::Refused(why) => ("✅", format!("refused: {why}")),
        Verdict::Detached => ("❌", "goes through".to_string()),
        Verdict::Broken(names) => (
            "❌",
            format!("goes through and breaks {}", names.join(", ")),
        ),
        Verdict::Skipped(why) => ("⚠️", format!("not checked: {why}")),
    };
    if finding.call_still_works == Some(false) {
        text += ", and the whole call no longer works afterwards";
    }
    (mark, text)
}

fn table(tx: &ContractTx, rows: impl Iterator<Item = [String; 4]>, last: &str) -> String {
    let mut out = format!("**Call {}**\n\n", cell(&tx.call.function()));
    let mut rows = rows.peekable();
    if rows.peek().is_none() {
        return out + "No signed authorization.\n";
    }
    out += &format!("| | Signed by | Starts at | {last} |\n| --- | --- | --- | --- |\n");
    for row in rows {
        out += &format!("| {} |\n", row.map(|text| cell(&text)).join(" | "));
    }
    out
}

/// Function names and errors come from the transaction and from contracts. They must not be able to
/// break the table, add a link or an image, or mention somebody.
fn cell(text: &str) -> String {
    let mut out = String::new();
    for character in text.chars().take(300) {
        match character {
            '✅' | '❌' | '⚠' | '\u{fe0f}' | ' ' | ',' | '-' | '…' => out.push(character),
            _ if character.is_control() => out.push(' '),
            _ if character.is_alphanumeric() => out.push(character),
            _ => out += &format!("&#{};", u32::from(character)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_a_transaction_stay_in_their_cell() {
        assert_eq!(cell("transfer 2"), "transfer 2");
        assert_eq!(
            cell("a|b\n[x](//e.example) @you <i>"),
            "a&#124;b &#91;x&#93;&#40;&#47;&#47;e&#46;example&#41; &#64;you &#60;i&#62;"
        );
    }
}
