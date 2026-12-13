//! `rtd-tgmcp` — the Model Context Protocol server over standard input/output.
//!
//! Reads one JSON-RPC message per line and writes at most one response per
//! request. The runtime connects lazily on the first `tools/call`, so
//! `initialize` and `tools/list` work without a network. Once connected, a
//! background thread forwards unsolicited updates as MCP notifications.

use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use rtd_agent::account::Credentials;
use rtd_agent::config::Config;
use rtd_agent::ops::Invoker;
use rtd_agent::runtime::{Handle, Runtime};
use serde_json::{Value, json};
use tokio::sync::broadcast::error::TryRecvError;

/// The shared standard-output writer.
type Out = Arc<Mutex<io::Stdout>>;

/// The server's lazily-connected client.
struct Client {
    /// The shared output stream for responses and notifications.
    out: Out,
    /// Kept alive so the runtime thread keeps serving.
    _runtime: Option<Runtime>,
    /// The operation handle, once connected.
    handle: Option<Handle>,
    /// Whether a connection has been attempted.
    attempted: bool,
    /// Whether the notifier thread has been started.
    notified: bool,
}

impl Client {
    /// Creates a not-yet-connected client.
    fn new(out: Out) -> Self {
        Self {
            out,
            _runtime: None,
            handle: None,
            attempted: false,
            notified: false,
        }
    }

    /// Connects on first use, returning the handle.
    fn ensure(&mut self) -> Result<Handle, rtd_client::Error> {
        if !self.attempted {
            self.attempted = true;
            let config = Config::from_env();
            let credentials = Credentials::from_env();
            let proxy = match rtd_agent::proxy::from_env() {
                Ok(proxy) => proxy,
                Err(error) => {
                    eprintln!("rtd-tgmcp: bad proxy configuration: {error}");
                    None
                }
            };
            match Runtime::connect_with(credentials, config.session_path, config.dc, proxy) {
                Ok(runtime) => {
                    self.handle = Some(runtime.handle());
                    self._runtime = Some(runtime);
                }
                Err(error) => {
                    // A failed attempt must not poison the server for its
                    // lifetime: clear the flag so the next call retries once
                    // the transport (e.g. the proxy) is reachable again.
                    self.attempted = false;
                    eprintln!("rtd-tgmcp: not connected: {error}");
                }
            }
        }
        let handle = self.handle.clone().ok_or(rtd_client::Error::Closed)?;
        if !self.notified {
            self.notified = true;
            spawn_notifier(handle.subscribe(), Arc::clone(&self.out));
        }
        Ok(handle)
    }
}

impl Invoker for Client {
    fn invoke(&mut self, method: rtd_tg::Method) -> rtd_client::Result<rtd_tg::Object> {
        let mut handle = self.ensure()?;
        match handle.invoke(method) {
            Ok(object) => Ok(object),
            Err(error) => Err(self.fail(error)),
        }
    }

    fn upload_file(&mut self, name: &str, data: &[u8]) -> rtd_client::Result<rtd_tg::InputFile> {
        let mut handle = self.ensure()?;
        match handle.upload_file(name, data) {
            Ok(file) => Ok(file),
            Err(error) => Err(self.fail(error)),
        }
    }

    fn download(
        &mut self,
        location: rtd_tg::InputFileLocation,
        size: usize,
        dc: i32,
    ) -> rtd_client::Result<Vec<u8>> {
        let mut handle = self.ensure()?;
        match handle.download(location, size, dc) {
            Ok(bytes) => Ok(bytes),
            Err(error) => Err(self.fail(error)),
        }
    }
}

impl Client {
    /// Drops the runtime on a non-RPC (transport/decode) error so the next
    /// call reconnects, and returns the error unchanged.
    fn fail(&mut self, error: rtd_client::Error) -> rtd_client::Error {
        if !matches!(error, rtd_client::Error::Rpc(_)) {
            self.handle = None;
            self._runtime = None;
            self.attempted = false;
            self.notified = false;
        }
        error
    }
}

fn main() {
    let out: Out = Arc::new(Mutex::new(io::stdout()));
    let mut client = Client::new(Arc::clone(&out));
    let stdin = io::stdin();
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
            let mut stdout = out
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if writeln!(stdout, "{response}").is_err() {
                break;
            }
            let _ = stdout.flush();
        }
    }
}

/// Forwards unsolicited updates as MCP notifications until the channel closes.
fn spawn_notifier(mut receiver: tokio::sync::broadcast::Receiver<rtd_tg::Updates>, out: Out) {
    thread::spawn(move || {
        loop {
            match receiver.try_recv() {
                Ok(updates) => {
                    let value = update_value(updates);
                    let notification = json!({
                        "jsonrpc": "2.0",
                        "method": "notifications/rtd/update",
                        "params": { "update": value }
                    });
                    let mut stdout = out
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    if writeln!(stdout, "{notification}").is_err() {
                        break;
                    }
                    let _ = stdout.flush();
                }
                Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(200)),
                Err(TryRecvError::Lagged(_)) => continue,
                Err(TryRecvError::Closed) => break,
            }
        }
    });
}

/// Renders an update envelope as JSON.
fn update_value(updates: rtd_tg::Updates) -> Value {
    let text = rtd_client::json::format(&rtd_tg::Object::Updates(Box::new(updates)));
    serde_json::from_str(&text).unwrap_or(Value::String(text))
}
