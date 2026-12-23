//! Check a Stellar transaction for authorizations that can be submitted on their own.
//!
//! Exit codes: 0 nothing found, 1 something found, 2 the check could not be done.

mod entries;
mod json;
mod markdown;
mod replay;
mod rpc;
mod tx;

use clap::{Parser, Subcommand, ValueEnum};
use soroban_sdk::xdr::ScAddress;
use std::{
    io::{IsTerminal, Read},
    process::ExitCode,
    str::FromStr,
};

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
}

#[derive(Subcommand)]
enum Command {
    /// Classify the authorization entries attached to a transaction. Works offline.
    Entries {
        /// The transaction as base64 XDR. Reads standard input when left out.
        #[arg(long)]
        tx: Option<String>,
    },
    /// Replay parts of a transaction against a copy of a live network's state.
    ///
    /// Reads ledger entries over RPC and runs everything on this machine. Nothing is signed with
    /// a real key and nothing is submitted.
    Replay {
        /// A Stellar RPC server, for example https://soroban-testnet.stellar.org
        #[arg(long, env = "STELLAR_RPC_URL", hide_env_values = true)]
        rpc_url: String,
        /// The transaction as base64 XDR. Reads standard input when left out.
        #[arg(long)]
        tx: Option<String>,
        /// Submit detached parts this many ledgers from now instead of at once.
        #[arg(long, default_value_t = 0, value_name = "LEDGERS")]
        later: u32,
        /// Accept detached parts that start at this function. Repeat for more than one.
        #[arg(long, value_name = "FUNCTION")]
        allow: Vec<String>,
        /// Take it for granted that this smart wallet signs. Repeat for more than one.
        #[arg(long, value_name = "CONTRACT", value_parser = contract)]
        assume_signed: Vec<ScAddress>,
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
    match run(Args::parse()) {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::from(2)
        }
    }
}

/// Returns whether anything was found.
fn run(args: Args) -> Result<bool, Box<dyn std::error::Error>> {
    match args.command {
        Command::Entries { tx } => {
            let tx = tx::decode(&input(tx)?)?;
            let attached = entries::classify(&tx);
            match args.format {
                Format::Text => print!("{}", entries::text(&tx, &attached)),
                Format::Json => println!("{:#}", json::entries(&tx, &attached)),
                Format::Markdown => print!("{}", markdown::entries(&tx, &attached)),
            }
            Ok(attached.iter().any(entries::Attached::is_exposed))
        }
        Command::Replay {
            rpc_url,
            tx,
            later,
            allow,
            assume_signed,
        } => {
            let tx = tx::decode(&input(tx)?)?;
            let report = replay::run(rpc::Http::new(&rpc_url), &tx, later, &assume_signed)?;
            match args.format {
                Format::Text => print!("{}", replay::text(&tx, &report)),
                Format::Json => println!("{:#}", json::replay(&tx, &report)),
                Format::Markdown => print!("{}", markdown::replay(&tx, &report)),
            }
            let allow: Vec<&str> = allow.iter().map(String::as_str).collect();
            let found = report.unexpected(&allow).count() > 0;
            if !found && report.skipped().count() > 0 {
                return Err("some entries could not be replayed, see SKIPPED above".into());
            }
            Ok(found)
        }
    }
}

fn input(tx: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(text) = tx {
        return Ok(text);
    }
    if std::io::stdin().is_terminal() {
        return Err("pass a transaction with --tx or pipe one in".into());
    }
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    Ok(text)
}
