//! The few Stellar RPC methods this tool reads. It never sends a transaction.

use serde_json::{json, Value};
use soroban_sdk::{
    testutils::LedgerInfo,
    xdr::{LedgerEntry, LedgerEntryData, LedgerEntryExt, LedgerKey, Limits, ReadXdr, WriteXdr},
};
use std::time::Duration;
use strayauth::LedgerSnapshot;

/// An RPC request failed or returned something unexpected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RpcError(pub String);

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RPC: {}", self.0)
    }
}

impl std::error::Error for RpcError {}

fn unexpected(method: &str, what: &str) -> RpcError {
    RpcError(format!("{method} returned no usable `{what}`"))
}

/// Sends one JSON-RPC request. Tests replace this with canned answers.
pub trait Transport {
    /// Returns the `result` of the response.
    fn request(&self, method: &str, params: Value) -> Result<Value, RpcError>;
}

/// How often a request is sent before giving up on a busy server.
const ATTEMPTS: u32 = 4;

/// Talks to a real RPC server.
pub struct Http {
    agent: ureq::Agent,
    url: String,
    /// The wait before the second attempt. It doubles each time.
    pause: Duration,
}

impl Http {
    pub fn new(url: &str) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        Self {
            agent: config.into(),
            url: url.to_string(),
            pause: Duration::from_secs(1),
        }
    }

    /// Send the request, and send it again while the server says that it is busy. Every request
    /// only reads, so repeating one is harmless.
    fn send(&self, body: &Value) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
        let mut pause = self.pause;
        for _ in 1..ATTEMPTS {
            match self.agent.post(&self.url).send_json(body) {
                Err(ureq::Error::StatusCode(429 | 502 | 503 | 504)) => std::thread::sleep(pause),
                other => return other,
            }
            pause *= 2;
        }
        self.agent.post(&self.url).send_json(body)
    }
}

impl Transport for Http {
    fn request(&self, method: &str, params: Value) -> Result<Value, RpcError> {
        let mut body = json!({ "jsonrpc": "2.0", "id": 1, "method": method });
        if !params.is_null() {
            body["params"] = params;
        }
        // The URL may contain an API key, so it never appears in an error message.
        let mut response = self
            .send(&body)
            .map_err(|error| RpcError(format!("{method} failed: {}", describe(&error))))?;
        let answer: Value = response
            .body_mut()
            .read_json()
            .map_err(|_| RpcError(format!("{method} did not return JSON")))?;
        result(method, answer)
    }
}

fn describe(error: &ureq::Error) -> String {
    match error {
        ureq::Error::StatusCode(code) => format!("HTTP status {code}"),
        ureq::Error::Timeout(_) => "timed out".to_string(),
        ureq::Error::HostNotFound => "host not found".to_string(),
        _ => "could not connect".to_string(),
    }
}

fn result(method: &str, mut answer: Value) -> Result<Value, RpcError> {
    if let Some(message) = answer["error"]["message"].as_str() {
        return Err(RpcError(format!("{method} failed: {message}")));
    }
    match answer["result"].take() {
        Value::Null => Err(unexpected(method, "result")),
        value => Ok(value),
    }
}

/// The latest ledger number, close time, protocol and network.
pub fn ledger_info(
    rpc: &dyn Transport,
    sha256: impl Fn(&[u8]) -> [u8; 32],
) -> Result<LedgerInfo, RpcError> {
    let ledger = rpc.request("getLatestLedger", Value::Null)?;
    let network = rpc.request("getNetwork", Value::Null)?;
    let number =
        |name: &str| integer(&ledger[name]).ok_or_else(|| unexpected("getLatestLedger", name));
    let small =
        |name: &str| u32::try_from(number(name)?).map_err(|_| unexpected("getLatestLedger", name));
    let passphrase = network["passphrase"]
        .as_str()
        .ok_or_else(|| unexpected("getNetwork", "passphrase"))?;
    Ok(LedgerInfo {
        protocol_version: small("protocolVersion")?,
        sequence_number: small("sequence")?,
        timestamp: number("closeTime")?,
        network_id: sha256(passphrase.as_bytes()),
        // Lifetime limits keep the SDK's defaults. They affect rent, not authorization.
        ..LedgerSnapshot::default().ledger_info()
    })
}

/// Some servers send numbers as strings.
fn integer(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

/// An entry and the last ledger it stays live, when it has one.
pub type Found = Option<(LedgerEntry, Option<u32>)>;

/// Read one ledger entry. `None` means it does not exist.
pub fn ledger_entry(rpc: &dyn Transport, key: &LedgerKey) -> Result<Found, RpcError> {
    const METHOD: &str = "getLedgerEntries";
    let encoded = key
        .to_xdr_base64(Limits::none())
        .map_err(|_| RpcError("a ledger key could not be encoded".to_string()))?;
    let answer = rpc.request(METHOD, json!({ "keys": [encoded] }))?;
    let entries = match &answer["entries"] {
        Value::Null => return Ok(None),
        list => list
            .as_array()
            .ok_or_else(|| unexpected(METHOD, "entries"))?,
    };
    let Some(entry) = entries.first() else {
        return Ok(None);
    };
    let data = entry["xdr"]
        .as_str()
        .and_then(|xdr| {
            LedgerEntryData::from_xdr_base64(
                xdr,
                Limits {
                    depth: 500,
                    len: 2_000_000,
                },
            )
            .ok()
        })
        .ok_or_else(|| unexpected(METHOD, "xdr"))?;
    let as_ledger = |value: &Value| integer(value).and_then(|n| u32::try_from(n).ok());
    Ok(Some((
        LedgerEntry {
            last_modified_ledger_seq: as_ledger(&entry["lastModifiedLedgerSeq"]).unwrap_or(0),
            data,
            ext: LedgerEntryExt::V0,
        },
        as_ledger(&entry["liveUntilLedgerSeq"]).filter(|ledger| *ledger > 0),
    )))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use soroban_sdk::xdr::{ContractCodeEntry, ContractCodeEntryExt, Hash, LedgerKeyContractCode};
    use std::{cell::RefCell, collections::BTreeMap};

    /// Answers each method with a fixed value and records what was asked.
    #[derive(Default)]
    pub(crate) struct Canned {
        pub answers: BTreeMap<&'static str, Value>,
        pub asked: RefCell<Vec<String>>,
    }

    impl Transport for Canned {
        fn request(&self, method: &str, _params: Value) -> Result<Value, RpcError> {
            self.asked.borrow_mut().push(method.to_string());
            self.answers
                .get(method)
                .cloned()
                .ok_or_else(|| RpcError(format!("no {method}")))
        }
    }

    pub(crate) fn canned(answers: &[(&'static str, Value)]) -> Canned {
        Canned {
            answers: answers.iter().cloned().collect(),
            ..Canned::default()
        }
    }

    pub(crate) fn code_key() -> LedgerKey {
        LedgerKey::ContractCode(LedgerKeyContractCode {
            hash: Hash([3; 32]),
        })
    }

    pub(crate) fn code_answer() -> Value {
        let data = LedgerEntryData::ContractCode(ContractCodeEntry {
            ext: ContractCodeEntryExt::V0,
            hash: Hash([3; 32]),
            code: vec![1, 2].try_into().unwrap(),
        });
        json!({ "entries": [{
            "xdr": data.to_xdr_base64(Limits::none()).unwrap(),
            "lastModifiedLedgerSeq": 7,
            "liveUntilLedgerSeq": 99
        }] })
    }

    #[test]
    fn reads_ledger_info_with_numbers_sent_as_text() {
        let rpc = canned(&[
            (
                "getLatestLedger",
                json!({ "protocolVersion": 30, "sequence": 12, "closeTime": "1700000000" }),
            ),
            ("getNetwork", json!({ "passphrase": "abc" })),
        ]);
        let info = ledger_info(&rpc, |bytes| [bytes.len() as u8; 32]).unwrap();
        assert_eq!((info.protocol_version, info.sequence_number), (30, 12));
        assert_eq!(info.timestamp, 1_700_000_000);
        assert_eq!(info.network_id, [3; 32]);
    }

    #[test]
    fn names_the_field_that_is_missing() {
        let rpc = canned(&[
            (
                "getLatestLedger",
                json!({ "protocolVersion": 30, "sequence": 12 }),
            ),
            ("getNetwork", json!({ "passphrase": "abc" })),
        ]);
        let error = ledger_info(&rpc, |_| [0; 32]).map(|_| ()).unwrap_err();
        assert!(error.0.contains("closeTime"), "{error}");
    }

    #[test]
    fn reads_an_entry_and_its_lifetime() {
        let rpc = canned(&[("getLedgerEntries", code_answer())]);
        let (entry, live_until) = ledger_entry(&rpc, &code_key()).unwrap().unwrap();
        assert_eq!((entry.last_modified_ledger_seq, live_until), (7, Some(99)));
    }

    #[test]
    fn a_missing_entry_is_not_an_error() {
        for answer in [json!({ "entries": [] }), json!({ "entries": null })] {
            let rpc = canned(&[("getLedgerEntries", answer)]);
            assert_eq!(ledger_entry(&rpc, &code_key()), Ok(None));
        }
    }

    #[test]
    fn an_unreadable_entry_is_an_error() {
        let rpc = canned(&[("getLedgerEntries", json!({ "entries": [{ "xdr": "???" }] }))]);
        assert!(ledger_entry(&rpc, &code_key()).is_err());
    }

    #[test]
    fn server_errors_keep_their_message() {
        let answer = json!({ "error": { "code": -1, "message": "slow down" } });
        assert!(result("getNetwork", answer)
            .unwrap_err()
            .0
            .contains("slow down"));
        assert!(result("getNetwork", json!({})).is_err());
    }

    /// A server that gives each connection the next status, then stops. Returns how many it saw.
    fn serve(statuses: &'static [&'static str]) -> (Http, std::thread::JoinHandle<usize>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut http = Http::new(&format!("http://{}", listener.local_addr().unwrap()));
        http.pause = Duration::from_millis(1);
        let server = std::thread::spawn(move || {
            for status in statuses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut part = [0; 1024];
                // The body is JSON without nesting after "method", so it ends with a brace.
                while !request.ends_with(b"}") {
                    let read = stream.read(&mut part).unwrap();
                    assert!(read > 0, "the client hung up");
                    request.extend_from_slice(&part[..read]);
                }
                let body = r#"{"result":7}"#;
                let length = body.len();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n\
                     Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
                )
                .unwrap();
            }
            statuses.len()
        });
        (http, server)
    }

    #[test]
    fn a_busy_server_is_asked_again() {
        let (http, server) = serve(&["429 Too Many Requests", "503 Busy", "200 OK"]);
        assert_eq!(http.request("getNetwork", Value::Null), Ok(json!(7)));
        assert_eq!(server.join().unwrap(), 3);
    }

    #[test]
    fn a_server_that_stays_busy_is_an_error() {
        let (http, server) = serve(&["429 Too Many Requests"; ATTEMPTS as usize]);
        let error = http.request("getNetwork", Value::Null).unwrap_err();
        assert!(error.0.contains("HTTP status 429"), "{error}");
        server.join().unwrap();
    }

    #[test]
    fn other_errors_are_not_repeated() {
        let (http, server) = serve(&["401 Unauthorized"]);
        let error = http.request("getNetwork", Value::Null).unwrap_err();
        assert!(error.0.contains("HTTP status 401"), "{error}");
        server.join().unwrap();
    }

    #[test]
    fn connection_errors_do_not_leak_the_url() {
        let rpc = Http::new("http://127.0.0.1:9/secret-api-key");
        let error = rpc.request("getNetwork", Value::Null).unwrap_err();
        assert!(!error.to_string().contains("secret-api-key"), "{error}");
    }
}
