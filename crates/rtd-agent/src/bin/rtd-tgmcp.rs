//! `rtd-tgmcp` — the Model Context Protocol server over standard input/output.
//!
//! Reads one JSON-RPC message per line and writes at most one response per
//! request. A live runtime is connected at startup; if it cannot connect, the
//! server still answers `initialize`/`tools/list` and reports an error for
//! `tools/call`.

use std::io::{self, BufRead, Write};

use rtd_agent::account::{Credentials, DEFAULT_DC};
use rtd_agent::config::Config;
use rtd_agent::ops::Invoker;
use rtd_agent::runtime::{Handle, Runtime};
use serde_json::Value;

/// The server's connection: a live runtime, or a stub when offline.
enum Client {
    Live {
        /// Kept alive so the runtime thread keeps serving.
        _runtime: Runtime,
        /// The operation handle.
        handle: Handle,
    },
    /// No connection; every operation fails.
    Stub,
}

impl Invoker for Client {
    fn invoke(&mut self, method: rtd_tg::Method) -> rtd_client::Result<rtd_tg::Object> {
        match self {
            Self::Live { handle, .. } => handle.invoke(method),
            Self::Stub => Err(rtd_client::Error::Closed),
        }
    }
}

fn main() {
    let mut client = connect();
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
        if let Some(response) = rtd_agent::mcp::handle(&request, &mut client) {
            if writeln!(stdout, "{response}").is_err() {
                break;
            }
            let _ = stdout.flush();
        }
    }
}

/// Connects a runtime, or returns a stub when the connection fails.
fn connect() -> Client {
    let config = Config::from_env();
    let credentials = Credentials::from_env();
    match Runtime::connect(credentials, config.session_path, DEFAULT_DC) {
        Ok(runtime) => {
            let handle = runtime.handle();
            Client::Live {
                _runtime: runtime,
                handle,
            }
        }
        Err(error) => {
            eprintln!("rtd-tgmcp: not connected: {error}");
            Client::Stub
        }
    }
}
