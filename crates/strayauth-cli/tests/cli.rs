//! The built program: what it prints and how it exits.

use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

const STRAY: &str = include_str!("fixtures/stray-entry.txt");
const TIED: &str = include_str!("fixtures/tied-entry.txt");

fn strayauth(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_strayauth"))
        .args(args)
        .env_remove("STELLAR_RPC_URL")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The program may exit without reading its input, which closes the pipe.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn a_stray_entry_exits_with_one() {
    let output = strayauth(&["entries"], STRAY);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("STRAY  can be submitted without the call"));
    assert!(stdout(&output).contains(".transfer\n"));
}

#[test]
fn a_tied_entry_exits_with_zero() {
    let output = strayauth(&["entries", "--tx", TIED.trim()], "");
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("ok     starts at the call itself"));
}

#[test]
fn bad_input_exits_with_two_and_explains_on_stderr() {
    let output = strayauth(&["entries"], "not a transaction");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .starts_with("error: "));
}

#[test]
fn json_output_marks_the_exposed_entry() {
    let output = strayauth(&["--format", "json", "entries"], STRAY);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["call"]["function"], "deposit");
    assert_eq!(report["entries"][0]["exposed"], true);
    assert_eq!(report["entries"][0]["tie"], "stray");
    assert_eq!(report["entries"][0]["root"]["function"], "transfer");
    assert!(report["entries"][0]["expires"].is_u64());
}

#[test]
fn an_unreachable_server_exits_with_two() {
    let output = strayauth(&["replay", "--rpc-url", "http://127.0.0.1:9/key"], STRAY);
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("RPC") && !error.contains("/key"), "{error}");
}

#[test]
fn replay_needs_a_server() {
    assert_eq!(strayauth(&["replay"], STRAY).status.code(), Some(2));
}

#[test]
fn only_contracts_can_be_assumed_to_sign() {
    let account = "GAAZI4TCR3TY5OJHCTJC2A4QSY6CJWJH5IAJTGKIN2ER7LBNVKOCCWN7";
    let args = [
        "replay",
        "--rpc-url",
        "http://127.0.0.1:9",
        "--assume-signed",
        account,
    ];
    let output = strayauth(&args, STRAY);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("starts with C"));
}

#[test]
fn markdown_output_is_a_table() {
    let output = strayauth(&["--format", "markdown", "entries"], STRAY);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(text.starts_with("**Call deposit**"), "{text}");
    let row = text.lines().last().unwrap();
    assert!(row.starts_with("| ❌ | "), "{row}");
    assert!(
        row.ends_with("| transfer | can be submitted without the call |"),
        "{row}"
    );
}

#[test]
fn github_output_is_one_annotation_for_an_exposed_entry_and_nothing_for_others() {
    let output = strayauth(&["--format", "github", "entries"], STRAY);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(
        text.starts_with("::error title=Stray authorization::"),
        "{text}"
    );
    assert!(
        text.ends_with(".transfer; can be submitted without the call\n"),
        "{text}"
    );

    let output = strayauth(&["--format", "github", "entries"], TIED);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

/// Write `bytes` to a file of this name in a directory that only tests use.
fn file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// Arguments that make each command read from `source`. Nothing answers at the server's address.
fn commands<'a>(source: &[&'a str]) -> [Vec<&'a str>; 2] {
    let replay = ["replay", "--rpc-url", "http://127.0.0.1:9"];
    [
        [&["entries"], source].concat(),
        [&replay[..], source].concat(),
    ]
}

#[test]
fn a_file_gives_the_same_result_as_the_option() {
    for (name, text, code) in [("stray.txt", STRAY, 1), ("tied.txt", TIED, 0)] {
        let path = file(name, text.as_bytes());
        let from_file = strayauth(&["entries", "--tx-file", path.to_str().unwrap()], "");
        let from_option = strayauth(&["entries", "--tx", text.trim()], "");
        assert_eq!(from_file.status.code(), Some(code));
        assert_eq!(from_file, from_option);
    }
}

/// It gets as far as asking the server, so the transaction was read.
#[test]
fn replay_reads_a_file_too() {
    let path = file("replay.txt", STRAY.as_bytes());
    let [_, args] = commands(&["--tx-file", path.to_str().unwrap()]);
    let output = strayauth(&args, "");
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("RPC"), "{error}");
}

#[test]
fn a_byte_order_mark_is_not_part_of_the_transaction() {
    let path = file("mark.txt", format!("\u{feff}{STRAY}").as_bytes());
    let output = strayauth(&["entries", "--tx-file", path.to_str().unwrap()], "");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

#[test]
fn the_option_and_the_file_exclude_each_other() {
    for args in commands(&["--tx", "AAAA", "--tx-file", "tx.txt"]) {
        let output = strayauth(&args, "");
        assert_eq!(output.status.code(), Some(2));
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("'--tx <TX>'") && error.contains("'--tx-file <PATH>'"),
            "{error}"
        );
    }
}

#[test]
fn a_missing_file_is_an_error_that_names_it() {
    for args in commands(&["--tx-file", "no-such-file.txt"]) {
        let output = strayauth(&args, STRAY);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.starts_with("error: cannot read no-such-file.txt: "),
            "{error}"
        );
    }
}

/// `>` in Windows PowerShell 5.1 writes this.
#[test]
fn a_utf_16_file_is_an_error_that_says_what_to_do() {
    let bytes: Vec<u8> = format!("\u{feff}{STRAY}")
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let path = file("utf-16.txt", &bytes);
    for args in commands(&["--tx-file", path.to_str().unwrap()]) {
        let output = strayauth(&args, "");
        assert_eq!(output.status.code(), Some(2));
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("utf-16.txt") && error.contains("must be saved as UTF-8"),
            "{error}"
        );
    }
}

#[test]
fn require_entries_fails_with_two_when_none_are_attached() {
    use soroban_sdk::xdr::{
        ContractId, Hash, HostFunction, InvokeContractArgs, InvokeHostFunctionOp, Limits, Memo,
        MuxedAccount, Operation, OperationBody, Preconditions, ScAddress, ScSymbol, SequenceNumber,
        Transaction, TransactionEnvelope, TransactionExt, Uint256, VecM, WriteXdr,
    };

    let op = Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::InvokeContract(InvokeContractArgs {
                contract_address: ScAddress::Contract(ContractId(Hash([9; 32]))),
                function_name: ScSymbol("ping".try_into().unwrap()),
                args: VecM::default(),
            }),
            auth: VecM::default(),
        }),
    };
    let empty_tx = TransactionEnvelope::Tx(soroban_sdk::xdr::TransactionV1Envelope {
        tx: Transaction {
            source_account: MuxedAccount::Ed25519(Uint256([1; 32])),
            fee: 100,
            seq_num: SequenceNumber(1),
            cond: Preconditions::None,
            memo: Memo::None,
            operations: vec![op].try_into().unwrap(),
            ext: TransactionExt::V0,
        },
        signatures: VecM::default(),
    })
    .to_xdr_base64(Limits::none())
    .unwrap();

    // Without --require-entries, an unsimulated transaction exits with 0.
    let ok = strayauth(&["entries", "--tx", &empty_tx], "");
    assert_eq!(ok.status.code(), Some(0));

    // With --require-entries, it exits with 2 and explains on stderr.
    let fail = strayauth(&["entries", "--require-entries", "--tx", &empty_tx], "");
    assert_eq!(fail.status.code(), Some(2));
    assert!(fail.stdout.is_empty());
    let stderr = String::from_utf8(fail.stderr).unwrap();
    assert!(
        stderr.starts_with("error: ") && stderr.contains("no authorization entries"),
        "{stderr}"
    );
}
