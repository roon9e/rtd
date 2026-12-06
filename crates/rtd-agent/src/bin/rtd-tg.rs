//! `rtd-tg` — the non-GUI Telegram client command surface.
//!
//! Prints machine-readable JSON by default. The command set grows with the
//! operation registry; this binary currently supports `help`, `version` and
//! `config`.

use std::process::ExitCode;

use rtd_agent::config::Config;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ERROR: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            print_help();
            Ok(())
        }
        Some("version" | "--version" | "-V") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("config") => {
            let config = Config::from_env();
            println!("{}", serde_json::to_string_pretty(&config)?);
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other:?}; run `rtd-tg help`").into()),
    }
}

fn print_help() {
    println!(
        "rtd-tg {} - non-GUI Telegram client",
        env!("CARGO_PKG_VERSION")
    );
    println!();
    println!("Usage: rtd-tg <command>");
    println!();
    println!("Commands:");
    println!("  config    Print the resolved configuration as JSON");
    println!("  version   Print the version");
    println!("  help      Print this help");
}
