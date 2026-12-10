//! The command runtime that owns the synchronous client.
//!
//! A dedicated thread owns the connection and serves operations over a channel,
//! so the MCP runtime is never blocked by the synchronous client. Unsolicited
//! updates seen while a call is in flight are forwarded to a broadcast channel
//! ([`Handle::subscribe`]); a timer thread refreshes the session salts. True
//! idle-time push (reading frames with no call pending) is the remaining part of
//! this milestone and needs the client transport split.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rtd_client::MuxClient;
use rtd_tg::{InputFile, InputFileLocation, Method, Object, Updates};
use tokio::sync::broadcast;

use crate::account::{Account, Credentials};
use crate::ops::Invoker;
use crate::{Error, Result};

/// How often the runtime refreshes the session salts.
const REFRESH_INTERVAL: Duration = Duration::from_secs(900);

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

    /// Reads one inbound frame without a pending call.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto or decode error.
    fn poll(&mut self) -> rtd_client::Result<Option<Updates>> {
        Ok(None)
    }

    /// Refreshes the session salts.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    fn refresh_salts(&mut self) -> rtd_client::Result<()> {
        Ok(())
    }

    /// Invokes `method`, surfacing a bare-vector result.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    fn invoke_raw(&mut self, method: Method) -> rtd_client::Result<rtd_client::InvokeResult> {
        self.invoke(method).map(rtd_client::InvokeResult::Object)
    }

    /// Uploads `data` under `name`, returning the file reference to send.
    ///
    /// The default reports that file transfer is unsupported, so a fake driver
    /// used in tests can implement only [`Driver::invoke`].
    ///
    /// # Errors
    ///
    /// Returns an "unsupported" error by default, or the transport, crypto,
    /// decode or RPC error when implemented.
    fn upload_file(&mut self, name: &str, data: &[u8]) -> rtd_client::Result<InputFile> {
        let _ = (name, data);
        Err(rtd_client::Error::Unexpected(
            "file transfer is not supported by this driver".to_owned(),
        ))
    }

    /// Downloads `size` bytes of `location` from datacenter `dc`.
    ///
    /// The default reports that file transfer is unsupported, so a fake driver
    /// used in tests can implement only [`Driver::invoke`].
    ///
    /// # Errors
    ///
    /// Returns an "unsupported" error by default, or the transport, crypto,
    /// decode or RPC error when implemented.
    fn download(
        &mut self,
        location: InputFileLocation,
        size: usize,
        dc: i32,
    ) -> rtd_client::Result<Vec<u8>> {
        let _ = (location, size, dc);
        Err(rtd_client::Error::Unexpected(
            "file transfer is not supported by this driver".to_owned(),
        ))
    }
}

impl Driver for Account {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        Account::invoke(self, method)
    }

    fn poll(&mut self) -> rtd_client::Result<Option<Updates>> {
        Account::poll(self)
    }

    fn refresh_salts(&mut self) -> rtd_client::Result<()> {
        Account::refresh_salts(self)
    }

    fn invoke_raw(&mut self, method: Method) -> rtd_client::Result<rtd_client::InvokeResult> {
        Account::invoke_raw(self, method)
    }
}

impl Driver for MuxClient {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        MuxClient::invoke(self, method)
    }

    fn invoke_raw(&mut self, method: Method) -> rtd_client::Result<rtd_client::InvokeResult> {
        MuxClient::invoke_raw(self, method)
    }
}

/// A driver that serves control calls over the multiplexed client and file
/// transfers over the account connection.
///
/// The multiplexed client delivers background updates but speaks a single
/// datacenter; the account connection is multi-datacenter and implements
/// uploads and downloads, so the two are split by command kind.
struct TransferDriver {
    /// Control and receive path (single datacenter).
    control: MuxClient,
    /// Transfer path (multi-datacenter upload/download).
    transfers: Account,
}

impl Driver for TransferDriver {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        MuxClient::invoke(&self.control, method)
    }

    fn invoke_raw(&mut self, method: Method) -> rtd_client::Result<rtd_client::InvokeResult> {
        MuxClient::invoke_raw(&self.control, method)
    }

    fn upload_file(&mut self, name: &str, data: &[u8]) -> rtd_client::Result<InputFile> {
        Account::upload_file(&mut self.transfers, name, data)
            .map_err(crate::account::into_client_error)
    }

    fn download(
        &mut self,
        location: InputFileLocation,
        size: usize,
        dc: i32,
    ) -> rtd_client::Result<Vec<u8>> {
        Account::download(&mut self.transfers, location, size, dc)
            .map_err(crate::account::into_client_error)
    }
}

/// A command for the runtime thread.
enum Command {
    /// Invoke a method and reply on the given channel.
    Invoke(Method, Sender<rtd_client::Result<Object>>),
    /// Invoke a method and reply with its raw (possibly vector) result.
    InvokeRaw(Method, Sender<rtd_client::Result<rtd_client::InvokeResult>>),
    /// Upload a file and reply with its input reference.
    Upload(String, Vec<u8>, Sender<rtd_client::Result<InputFile>>),
    /// Download a file location and reply with its bytes.
    Download(
        InputFileLocation,
        usize,
        i32,
        Sender<rtd_client::Result<Vec<u8>>>,
    ),
    /// Read one frame without a pending call.
    Poll(Sender<rtd_client::Result<Option<Updates>>>),
    /// Refresh the session salts.
    Refresh,
    /// Stop the runtime thread.
    Stop,
}

/// A cloneable handle that implements [`Invoker`] by forwarding to the runtime.
#[derive(Clone)]
pub struct Handle {
    tx: Sender<Command>,
    updates: broadcast::Sender<Updates>,
}

impl Handle {
    /// Subscribes to unsolicited updates delivered to the runtime.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Updates> {
        self.updates.subscribe()
    }

    /// Reads one inbound frame without a pending call.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto or decode error.
    pub fn poll(&mut self) -> rtd_client::Result<Option<Updates>> {
        let (reply_tx, reply_rx) = channel();
        self.tx
            .send(Command::Poll(reply_tx))
            .map_err(|_| rtd_client::Error::Closed)?;
        reply_rx.recv().map_err(|_| rtd_client::Error::Closed)?
    }

    /// Uploads `data` under `name` through the runtime thread.
    ///
    /// # Errors
    ///
    /// Returns the transport, crypto, decode or RPC error, or
    /// [`rtd_client::Error::Closed`] when the runtime has stopped.
    pub fn upload_file(&mut self, name: &str, data: &[u8]) -> rtd_client::Result<InputFile> {
        let (reply_tx, reply_rx) = channel();
        self.tx
            .send(Command::Upload(name.to_owned(), data.to_vec(), reply_tx))
            .map_err(|_| rtd_client::Error::Closed)?;
        reply_rx.recv().map_err(|_| rtd_client::Error::Closed)?
    }

    /// Downloads `size` bytes of `location` from datacenter `dc` through the
    /// runtime thread.
    ///
    /// # Errors
    ///
    /// Returns the transport, crypto, decode or RPC error, or
    /// [`rtd_client::Error::Closed`] when the runtime has stopped.
    pub fn download(
        &mut self,
        location: InputFileLocation,
        size: usize,
        dc: i32,
    ) -> rtd_client::Result<Vec<u8>> {
        let (reply_tx, reply_rx) = channel();
        self.tx
            .send(Command::Download(location, size, dc, reply_tx))
            .map_err(|_| rtd_client::Error::Closed)?;
        reply_rx.recv().map_err(|_| rtd_client::Error::Closed)?
    }
}

impl Invoker for Handle {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        let (reply_tx, reply_rx) = channel();
        self.tx
            .send(Command::Invoke(method, reply_tx))
            .map_err(|_| rtd_client::Error::Closed)?;
        reply_rx.recv().map_err(|_| rtd_client::Error::Closed)?
    }

    fn invoke_result(&mut self, method: Method) -> rtd_client::Result<rtd_client::InvokeResult> {
        let (reply_tx, reply_rx) = channel();
        self.tx
            .send(Command::InvokeRaw(method, reply_tx))
            .map_err(|_| rtd_client::Error::Closed)?;
        reply_rx.recv().map_err(|_| rtd_client::Error::Closed)?
    }

    fn upload_file(&mut self, name: &str, data: &[u8]) -> rtd_client::Result<InputFile> {
        Handle::upload_file(self, name, data)
    }

    fn download(
        &mut self,
        location: InputFileLocation,
        size: usize,
        dc: i32,
    ) -> rtd_client::Result<Vec<u8>> {
        Handle::download(self, location, size, dc)
    }
}

/// The runtime actor owning one connection on a dedicated thread.
pub struct Runtime {
    tx: Sender<Command>,
    updates: broadcast::Sender<Updates>,
    join: Option<JoinHandle<()>>,
}

impl Runtime {
    /// Spawns the runtime over an already-built driver.
    pub fn spawn(driver: impl Driver) -> Self {
        let (updates, _) = broadcast::channel(256);
        let (tx, rx) = channel();
        let join = thread::spawn(move || serve(driver, &rx));
        Self {
            tx,
            updates,
            join: Some(join),
        }
    }

    /// Connects an [`Account`] and spawns the runtime over it.
    ///
    /// The connection is established on the runtime thread, so a connection
    /// failure is reported here rather than on the first call. A detached timer
    /// thread refreshes the session salts for the runtime's lifetime.
    ///
    /// # Errors
    ///
    /// Returns the connection error.
    pub fn connect(
        credentials: Credentials,
        session_path: impl Into<PathBuf>,
        home_dc: i32,
    ) -> Result<Self> {
        Self::connect_with(credentials, session_path, home_dc, None)
    }

    /// Connects an [`Account`] through an optional proxy and spawns the runtime.
    ///
    /// # Errors
    ///
    /// Returns the connection error.
    pub fn connect_with(
        credentials: Credentials,
        session_path: impl Into<PathBuf>,
        home_dc: i32,
        proxy: Option<crate::proxy::Proxy>,
    ) -> Result<Self> {
        let path = session_path.into();
        let (updates, _) = broadcast::channel(256);
        let (tx, rx) = channel();
        let (ready_tx, ready_rx) = channel();
        let handler = updates.clone();
        let join = thread::spawn(move || {
            match crate::account::connect_mux_with(&credentials, path, home_dc, proxy) {
                Ok((mux, transfers)) => {
                    mux.set_update_handler(move |update| {
                        let _ = handler.send(update);
                    });
                    let _ = ready_tx.send(Ok(()));
                    serve(
                        TransferDriver {
                            control: mux,
                            transfers,
                        },
                        &rx,
                    );
                }
                Err(error) => {
                    let _ = ready_tx.send(Err(error));
                }
            }
        });
        let refresh_tx = tx.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(REFRESH_INTERVAL);
                if refresh_tx.send(Command::Refresh).is_err() {
                    break;
                }
            }
        });
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                tx,
                updates,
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
            updates: self.updates.clone(),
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
            Command::InvokeRaw(method, reply) => {
                let _ = reply.send(driver.invoke_raw(method));
            }
            Command::Upload(name, data, reply) => {
                let _ = reply.send(driver.upload_file(&name, &data));
            }
            Command::Download(location, size, dc, reply) => {
                let _ = reply.send(driver.download(location, size, dc));
            }
            Command::Poll(reply) => {
                let _ = reply.send(driver.poll());
            }
            Command::Refresh => {
                let _ = driver.refresh_salts();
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

    #[test]
    fn handle_polls_without_a_pending_call() {
        let runtime = Runtime::spawn(Ack);
        let mut handle = runtime.handle();
        assert!(handle.poll().expect("poll").is_none());
    }

    /// A driver that echoes the bytes it is asked to transfer.
    struct TransferEcho;

    impl Driver for TransferEcho {
        fn invoke(&mut self, _method: Method) -> rtd_client::Result<Object> {
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }

        fn upload_file(
            &mut self,
            name: &str,
            data: &[u8],
        ) -> rtd_client::Result<rtd_tg::InputFile> {
            Ok(rtd_tg::InputFile::InputFile {
                id: i64::try_from(data.len()).expect("len"),
                parts: 1,
                name: name.to_owned(),
                md5_checksum: String::new(),
            })
        }

        fn download(
            &mut self,
            _location: rtd_tg::InputFileLocation,
            size: usize,
            dc: i32,
        ) -> rtd_client::Result<Vec<u8>> {
            assert_eq!(dc, 4);
            Ok(vec![7u8; size])
        }
    }

    #[test]
    fn handle_transfers_through_the_driver() {
        let runtime = Runtime::spawn(TransferEcho);
        let mut handle = runtime.handle();
        let file = handle.upload_file("a.bin", &[1, 2, 3]).expect("upload");
        match file {
            rtd_tg::InputFile::InputFile { id, name, .. } => {
                assert_eq!(id, 3);
                assert_eq!(name, "a.bin");
            }
            _ => panic!("expected a small input file"),
        }
        let location = rtd_tg::InputFileLocation::InputDocumentFileLocation {
            id: 1,
            access_hash: 2,
            file_reference: Vec::new(),
            thumb_size: String::new(),
        };
        let bytes = handle.download(location, 5, 4).expect("download");
        assert_eq!(bytes, vec![7u8; 5]);
    }
}
