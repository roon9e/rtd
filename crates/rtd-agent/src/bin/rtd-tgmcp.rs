//! `rtd-tgmcp` — the Model Context Protocol server over standard input/output.
//!
//! Reads one JSON-RPC message per line and writes at most one response per
//! request. The runtime connects lazily on the first `tools/call`, so
//! `initialize` and `tools/list` work without a network; if the connection
//! fails, tool calls report an error.

use std::io::{self, BufRead, Write};

use rtd_agent::account::{Credentials, DEFAULT_DC};
use rtd_agent::config::Config;
use rtd_agent::ops::Invoker;
use rtd_agent::runtime::{Handle, Runtime};
use serde_json::Value;

/// The server's lazily-connected client.
struct Client {
    /// Kept alive so the runtime thread keeps serving.
    _runtime: Option<Runtime>,
    /// The operation handle, once connected.
    handle: Option<Handle>,
    /// Whether a connection has been attempted.
    attempted: bool,
}

impl Client {
    /// Creates a not-yet-connected client.
    fn new() -> Self {
        Self {
            _runtime: None,
            handle: None,
            attempted: false,
        }
    }

    /// Connects on first use, returning the handle.
    fn ensure(&mut self) -> Result<Handle, rtd_client::Error> {
        if !self.attempted {
            self.attempted = true;
            let config = Config::from_env();
            let credentials = Credentials::from_env();
            match Runtime::connect(credentials, config.session_path, DEFAULT_DC) {
                Ok(runtime) => {
                    self.handle = Some(runtime.handle());
                    self._runtime = Some(runtime);
                }
                Err(error) => eprintln!("rtd-tgmcp: not connected: {error}"),
            }
        }
        self.handle.clone().ok_or(rtd_client::Error::Closed)
    }
}

impl Invoker for Client {
    fn invoke(&mut self, method: rtd_tg::Method) -> rtd_client::Result<rtd_tg::Object> {
        self.ensure()?.invoke(method)
    }
}

fn main() {
    let mut client = Client::new();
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
