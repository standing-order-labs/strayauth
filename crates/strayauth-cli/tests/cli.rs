//! The built program: what it prints and how it exits.

use std::{
    io::Write,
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
