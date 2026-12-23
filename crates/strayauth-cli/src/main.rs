//! Check a Stellar transaction for authorizations that can be submitted on their own.
//!
//! Exit codes: 0 nothing found, 1 something found, 2 the check could not be done.

mod entries;
mod rpc;
mod tx;

use clap::{Parser, Subcommand};
use std::{
    io::{IsTerminal, Read},
    process::ExitCode,
};

#[derive(Parser)]
#[command(name = "strayauth", version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Classify the authorization entries attached to a transaction. Works offline.
    Entries {
        /// The transaction as base64 XDR. Reads standard input when left out.
        #[arg(long)]
        tx: Option<String>,
    },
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
            print!("{}", entries::text(&tx, &attached));
            Ok(attached.iter().any(entries::Attached::is_exposed))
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
