//! `rtd-tgmcp` — the Model Context Protocol server over standard input/output.
//!
//! Reads one JSON-RPC message per line and writes at most one response per
//! request. See [`rtd_agent::mcp`] for the protocol handling.

use std::io::{self, BufRead, Write};

use serde_json::Value;

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(request) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if let Some(response) = rtd_agent::mcp::handle(&request) {
            if writeln!(stdout, "{response}").is_err() {
                break;
            }
            let _ = stdout.flush();
        }
    }
}
