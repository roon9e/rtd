//! The command runtime that owns the synchronous client.
//!
//! A dedicated thread owns the connection and serves operations over a channel,
//! so the MCP runtime is never blocked by the synchronous client. For now the
//! thread processes one command at a time; the push milestone upgrades it to an
//! event loop that multiplexes inbound frames and commands so no call blocks the
//! receive path.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};

use rtd_tg::{Method, Object};

use crate::account::{Account, Credentials};
use crate::ops::Invoker;
use crate::{Error, Result};

/// A connection driver the runtime owns on its thread.
///
/// Implemented by [`Account`] over a live connection; tests implement it over a
/// fake, so the runtime can be exercised without a network.
pub trait Driver: Send + 'static {
    /// Invokes `method` on the owned connection.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object>;
}

impl Driver for Account {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        Account::invoke(self, method)
    }
}

/// A command for the runtime thread.
enum Command {
    /// Invoke a method and reply on the given channel.
    Invoke(Method, Sender<rtd_client::Result<Object>>),
    /// Stop the runtime thread.
    Stop,
}

/// A cloneable handle that implements [`Invoker`] by forwarding to the runtime.
#[derive(Clone)]
pub struct Handle {
    tx: Sender<Command>,
}

impl Invoker for Handle {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        let (reply_tx, reply_rx) = channel();
        self.tx
            .send(Command::Invoke(method, reply_tx))
            .map_err(|_| rtd_client::Error::Closed)?;
        reply_rx.recv().map_err(|_| rtd_client::Error::Closed)?
    }
}

/// The runtime actor owning one connection on a dedicated thread.
pub struct Runtime {
    tx: Sender<Command>,
    join: Option<JoinHandle<()>>,
}

impl Runtime {
    /// Spawns the runtime over an already-built driver.
    pub fn spawn(driver: impl Driver) -> Self {
        let (tx, rx) = channel();
        let join = thread::spawn(move || serve(driver, &rx));
        Self {
            tx,
            join: Some(join),
        }
    }

    /// Connects an [`Account`] and spawns the runtime over it.
    ///
    /// The connection is established on the runtime thread, so a connection
    /// failure is reported here rather than on the first call.
    ///
    /// # Errors
    ///
    /// Returns the connection error.
    pub fn connect(
        credentials: Credentials,
        session_path: impl Into<PathBuf>,
        home_dc: i32,
    ) -> Result<Self> {
        let path = session_path.into();
        let (tx, rx) = channel();
        let (ready_tx, ready_rx) = channel();
        let join = thread::spawn(move || match Account::connect(credentials, path, home_dc) {
            Ok(account) => {
                let _ = ready_tx.send(Ok(()));
                serve(account, &rx);
            }
            Err(error) => {
                let _ = ready_tx.send(Err(error));
            }
        });
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                tx,
                join: Some(join),
            }),
            Ok(Err(error)) => {
                drop(tx);
                let _ = join.join();
                Err(error)
            }
            Err(_) => Err(Error::from("runtime stopped before connecting")),
        }
    }

    /// Returns a cloneable handle to submit operations.
    #[must_use]
    pub fn handle(&self) -> Handle {
        Handle {
            tx: self.tx.clone(),
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Stop);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Serves commands until the channel closes or a stop is requested.
fn serve(mut driver: impl Driver, rx: &Receiver<Command>) {
    while let Ok(command) = rx.recv() {
        match command {
            Command::Invoke(method, reply) => {
                let _ = reply.send(driver.invoke(method));
            }
            Command::Stop => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use rtd_tg::{Bool, HelpGetConfig, Method, Object};

    use super::{Driver, Runtime};
    use crate::ops::Invoker;

    /// A driver that acknowledges every call.
    struct Ack;

    impl Driver for Ack {
        fn invoke(&mut self, _method: Method) -> rtd_client::Result<Object> {
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }
    }

    #[test]
    fn handle_serves_concurrent_calls() {
        let runtime = Runtime::spawn(Ack);
        let mut handle = runtime.handle();
        let worker = handle.clone();
        let thread = std::thread::spawn(move || {
            let mut worker = worker;
            for _ in 0..3 {
                let _ = worker.invoke(Method::HelpGetConfig(Box::new(HelpGetConfig)));
            }
        });
        for _ in 0..3 {
            let _ = handle.invoke(Method::HelpGetConfig(Box::new(HelpGetConfig)));
        }
        thread.join().expect("worker");
    }
}
