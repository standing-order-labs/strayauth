//! Check a Stellar transaction for authorizations that can be submitted on their own.
//!
//! Exit codes: 0 nothing found, 1 something found, 2 the check could not be done.

mod entries;
mod github;
mod json;
mod markdown;
mod replay;
mod rpc;
mod tx;

use clap::{Args as Options, Parser, Subcommand, ValueEnum};
use soroban_sdk::xdr::ScAddress;
use std::{
    io::{IsTerminal, Read},
    path::{Path, PathBuf},
    process::ExitCode,
    str::FromStr,
};
use strayauth::Report;

#[derive(Parser)]
#[command(name = "strayauth", version, about, long_about = None)]
struct Args {
    /// How to print the report.
    #[arg(long, global = true, value_enum, default_value_t = Format::Text)]
    format: Format,
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
    /// A table for a pull request or a CI job summary.
    Markdown,
    /// One GitHub annotation for each finding that affects the exit code, and nothing else.
    Github,
}

/// Where the transaction comes from. Both commands take the same options.
#[derive(Options)]
struct Source {
    /// The transaction as base64 XDR. Reads standard input when left out.
    #[arg(long, conflicts_with = "tx_file")]
    tx: Option<String>,
    /// A UTF-8 file that holds the transaction as base64 XDR.
    #[arg(long, value_name = "PATH")]
    tx_file: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Classify the authorization entries attached to a transaction. Works offline.
    Entries {
        #[command(flatten)]
        source: Source,
        /// Exit with code 2 when the transaction carries no authorization entries.
        #[arg(long)]
        require_entries: bool,
    },
    /// Replay parts of a transaction against a copy of a live network's state.
    ///
    /// Reads ledger entries over RPC and runs everything on this machine. Nothing is signed with
    /// a real key and nothing is submitted.
    Replay {
        /// A Stellar RPC server, for example https://soroban-testnet.stellar.org. When neither this
        /// nor --ledger-file is given, it is read from STELLAR_RPC_URL.
        #[arg(long, value_name = "URL", conflicts_with = "ledger_file")]
        rpc_url: Option<String>,
        /// A ledger saved by `stellar snapshot create`, to replay from without a network.
        #[arg(long, value_name = "PATH")]
        ledger_file: Option<PathBuf>,
        #[command(flatten)]
        source: Source,
        /// Submit detached parts this many ledgers from now instead of at once.
        #[arg(long, default_value_t = 0, value_name = "LEDGERS")]
        later: u32,
        /// Accept detached parts that start at this function. Repeat for more than one.
        #[arg(long, value_name = "FUNCTION")]
        allow: Vec<String>,
        /// Take it for granted that this smart wallet signs. Repeat for more than one.
        #[arg(long, value_name = "CONTRACT", value_parser = contract)]
        assume_signed: Vec<ScAddress>,
        /// Print addresses in full in the text report and in errors, to copy them.
        #[arg(long)]
        full_addresses: bool,
    },
}

/// Read a `C...` address.
fn contract(text: &str) -> Result<ScAddress, String> {
    match ScAddress::from_str(text) {
        Ok(address @ ScAddress::Contract(_)) => Ok(address),
        _ => Err("expected a contract address that starts with C".to_string()),
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    let github = matches!(args.format, Format::Github);
    match run(args) {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(why) => {
            let why = why.to_string();
            eprintln!("error: {}", if github { github::plain(&why) } else { why });
            ExitCode::from(2)
        }
    }
}

/// The names at which no detached part starts, each one once.
///
/// A part that broke an invariant counts as a match: the name is spelled correctly. A part that was
/// skipped does not, because nobody knows whether it can be detached.
fn unmatched<'a>(allow: &[&'a str], report: &Report) -> std::collections::BTreeSet<&'a str> {
    let roots = report.detached().filter_map(|finding| finding.entry.root());
    let detached: Vec<String> = roots.map(|root| root.function()).collect();
    let names = allow.iter().copied();
    names
        .filter(|name| !detached.iter().any(|root| root == name))
        .collect()
}

/// Returns whether anything was found.
fn run(args: Args) -> Result<bool, Box<dyn std::error::Error>> {
    match args.command {
        Command::Entries {
            source,
            require_entries,
        } => {
            let tx = tx::decode(&input(source)?)?;
            if require_entries && tx.auth.is_empty() {
                return Err(
                    "the transaction has no authorization entries attached (simulate it first)"
                        .into(),
                );
            }
            let attached = entries::classify(&tx);
            match args.format {
                Format::Text => print!("{}", entries::text(&tx, &attached)),
                Format::Json => println!("{:#}", json::entries(&tx, &attached)),
                Format::Markdown => print!("{}", markdown::entries(&tx, &attached)),
                Format::Github => print!("{}", github::entries(&attached)),
            }
            Ok(attached.iter().any(entries::Attached::is_exposed))
        }
        Command::Replay {
            rpc_url,
            ledger_file,
            source,
            later,
            allow,
            assume_signed,
            full_addresses,
        } => {
            let ledger = ledger(rpc_url, ledger_file)?;
            let tx = tx::decode(&input(source)?)?;
            let report = match ledger {
                Ledger::File(snapshot) => {
                    replay::run_on_file(*snapshot, &tx, later, &assume_signed)
                }
                Ledger::Rpc(url) => replay::run(rpc::Http::new(&url), &tx, later, &assume_signed),
            };
            // An error can name an address too, such as the wallet to pass to `--assume-signed`.
            let report = report.map_err(|why| match full_addresses {
                true => format!("{why:#}"),
                false => why.to_string(),
            })?;
            let allow: Vec<&str> = allow.iter().map(String::as_str).collect();
            match args.format {
                Format::Text => print!("{}", replay::text(&tx, &report, &allow, full_addresses)),
                Format::Json => println!("{:#}", json::replay(&tx, &report, &allow)),
                Format::Markdown => print!("{}", markdown::replay(&tx, &report, &allow)),
                Format::Github => print!("{}", github::replay(&report, &allow)),
            }
            for name in unmatched(&allow, &report) {
                eprintln!("warning: --allow {name} matched no detached part");
            }
            let found = report.unexpected(&allow).count() > 0;
            if !found && report.skipped().count() > 0 {
                return Err("some entries could not be replayed, see SKIPPED above".into());
            }
            Ok(found)
        }
    }
}

/// Where `strayauth replay` reads the ledger.
enum Ledger {
    File(Box<strayauth::LedgerSnapshot>),
    Rpc(String),
}

/// A file wins over the setting `STELLAR_RPC_URL`, which may be set for other programs. Clap refuses
/// `--rpc-url` together with `--ledger-file`, which is why the setting is not read by clap.
fn ledger(rpc_url: Option<String>, file: Option<PathBuf>) -> Result<Ledger, String> {
    if let Some(path) = file {
        return Ok(Ledger::File(Box::new(snapshot(&path)?)));
    }
    let url = rpc_url.or_else(|| std::env::var("STELLAR_RPC_URL").ok());
    match url.filter(|url| !url.is_empty()) {
        Some(url) => Ok(Ledger::Rpc(url)),
        None => Err("pass --rpc-url or --ledger-file, or set STELLAR_RPC_URL".to_string()),
    }
}

/// Read a ledger that `stellar snapshot create` wrote. A file that is missing, or is not such a ledger,
/// is an error with the path in it, never a panic.
fn snapshot(path: &Path) -> Result<strayauth::LedgerSnapshot, String> {
    let file = std::fs::File::open(path)
        .map_err(|why| format!("cannot read {}: {why}", path.display()))?;
    strayauth::LedgerSnapshot::read(std::io::BufReader::new(file)).map_err(|why| {
        format!(
            "cannot read {} as a ledger saved by `stellar snapshot create`: {why}",
            path.display()
        )
    })
}

fn input(source: Source) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(text) = source.tx {
        return Ok(text);
    }
    if let Some(path) = source.tx_file {
        return Ok(read(&path)?);
    }
    if std::io::stdin().is_terminal() {
        return Err("pass a transaction with --tx or --tx-file, or pipe one in".into());
    }
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    Ok(text)
}

/// Read a text file. Some Windows programs put a byte order mark in front, which is not part of the
/// text, and some write UTF-16.
fn read(path: &Path) -> Result<String, String> {
    let bytes =
        std::fs::read(path).map_err(|why| format!("cannot read {}: {why}", path.display()))?;
    let text = String::from_utf8(bytes).map_err(|_| {
        format!(
            "cannot read {}: the file must be saved as UTF-8",
            path.display()
        )
    })?;
    Ok(text.trim_start_matches('\u{feff}').to_string())
}
