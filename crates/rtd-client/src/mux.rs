//! A multiplexed client: a background reader decodes inbound frames while the
//! caller writes requests.
//!
//! The synchronous [`Client`](crate::Client) owns its transport and reads only
//! while a call awaits its reply. [`MuxClient`] splits the two directions: a
//! dedicated reader thread drains frames and routes each one to the pending
//! request that awaits it or, for unsolicited frames, to the update handler. A
//! caller therefore never blocks the receive path, several calls can be in
//! flight at once, and updates are delivered even when no call is pending.
//!
//! Trade-off: the multiplexed path currently speaks a plain (non-obfuscated)
//! transport, because splitting an obfuscated stream is a separate concern.

use std::collections::HashMap;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use rtd_bin::{Reader, Writer};
use rtd_crypto::SystemRandom;
use rtd_mt::{
    BadMsgNotification, DecodeLimits as ServiceDecodeLimits, Decoder as ServiceDecoder, MsgsAck,
    Object as ServiceObject, RpcError,
};
use rtd_proto::{
    GZIP_TYPE_ID, Gzip, MESSAGE_CONTAINER_TYPE_ID, MessageContainer, RPC_RESULT_TYPE_ID, RpcResult,
};
use rtd_tg::{
    DecodeLimits, Decoder, HelpGetConfig, InitConnection, InvokeWithLayer, Method, Object, Update,
    Updates,
};

use crate::client::{InitParams, InvokeResult};
use crate::error::{Error, Result};
use crate::session::{ClientSession, SessionData};
use crate::transport::{ReadTransport, WriteTransport};

/// `bad_server_salt` constructor id.
const BAD_SERVER_SALT_ID: u32 = 0xedab_447b;
/// `bad_msg_notification` constructor id.
const BAD_MSG_NOTIFICATION_ID: u32 = 0xa7ef_f811;
/// The bare-vector constructor magic.
const VECTOR_TYPE_ID: u32 = 0x1cb5_c415;

/// The established session, shared by the reader and callers.
type SharedSession = Arc<Mutex<ClientSession>>;
/// Requests awaiting replies, keyed by message id.
type PendingMap = Arc<Mutex<HashMap<i64, Pending>>>;
/// The write half, shared by the reader (acks) and callers.
type SharedWriter = Arc<Mutex<Box<dyn WriteTransport + Send>>>;
/// The registered update handler.
type UpdateHandler = Option<Box<dyn FnMut(Updates) + Send>>;
/// The update handler behind a lock.
type SharedHandler = Arc<Mutex<UpdateHandler>>;

/// The shared state a reader and callers agree on.
struct Shared {
    session: SharedSession,
    pending: PendingMap,
    writer: SharedWriter,
    handler: SharedHandler,
}

/// A request awaiting its reply.
struct Pending {
    /// The encoded request body, kept so it can be resent after a salt change.
    body: Vec<u8>,
    /// The reply channel for the waiting caller.
    reply: Sender<Result<InvokeResult>>,
}

/// A client whose reader runs on its own thread.
pub struct MuxClient {
    shared: Shared,
    layer: i32,
    reader: Option<JoinHandle<()>>,
    shutdown: Box<dyn Fn() + Send + Sync>,
}

impl MuxClient {
    /// Spawns a multiplexed client over split read and write transports.
    ///
    /// [`MuxClient::initialize`] must run once on a fresh session. `shutdown`
    /// closes the transport (for example by shutting down the socket) so the
    /// reader thread unblocks when the client is dropped.
    pub fn spawn<R, W, F>(
        read: R,
        write: W,
        session: ClientSession,
        layer: i32,
        shutdown: F,
    ) -> Self
    where
        R: ReadTransport + Send + 'static,
        W: WriteTransport + Send + 'static,
        F: Fn() + Send + Sync + 'static,
    {
        let shared = Shared {
            session: Arc::new(Mutex::new(session)),
            pending: Arc::new(Mutex::new(HashMap::new())),
            writer: Arc::new(Mutex::new(Box::new(write) as Box<dyn WriteTransport + Send>)),
            handler: Arc::new(Mutex::new(None)),
        };
        let reader = {
            let session = Arc::clone(&shared.session);
            let pending = Arc::clone(&shared.pending);
            let writer = Arc::clone(&shared.writer);
            let handler = Arc::clone(&shared.handler);
            thread::spawn(move || reader_loop(read, &session, &pending, &writer, &handler))
        };
        Self {
            shared,
            layer,
            reader: Some(reader),
            shutdown: Box::new(shutdown),
        }
    }

    /// Sets the handler for unsolicited updates.
    pub fn set_update_handler(&self, handler: impl FnMut(Updates) + Send + 'static) {
        *lock(&self.shared.handler) = Some(Box::new(handler));
    }

    /// Returns the current server salt.
    #[must_use]
    pub fn salt(&self) -> i64 {
        lock(&self.shared.session).salt()
    }

    /// Snapshots the session for persistence.
    #[must_use]
    pub fn session_data(&self) -> SessionData {
        lock(&self.shared.session).snapshot()
    }

    /// Establishes the session with `initConnection`, invoking `help.getConfig`.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn initialize(&self, params: InitParams) -> Result<Object> {
        let init = Method::InitConnection(Box::new(InitConnection {
            flags: 0,
            api_id: params.api_id,
            device_model: params.device_model,
            system_version: params.system_version,
            app_version: params.app_version,
            system_lang_code: params.system_lang_code,
            lang_pack: params.lang_pack,
            lang_code: params.lang_code,
            proxy: None,
            params: None,
            query: Box::new(Method::HelpGetConfig(Box::new(HelpGetConfig))),
        }));
        self.invoke_raw(init)?.into_object()
    }

    /// Invokes one method and returns its single-object result.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error, or
    /// [`Error::Unexpected`] for a bare-vector result.
    pub fn invoke(&self, method: Method) -> Result<Object> {
        self.invoke_raw(method).map(InvokeResult::into_object)?
    }

    /// Invokes one method and returns its raw (object or vector) result.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn invoke_raw(&self, method: Method) -> Result<InvokeResult> {
        let body = wrap_layer(self.layer, method);
        let (message, frame, ack_ids) = {
            let mut session = lock(&self.shared.session);
            let message = session.allocate_content();
            let frame = session.encode(message, &body, &mut SystemRandom);
            let ack_ids = session.take_acks();
            (message, frame, ack_ids)
        };
        if !ack_ids.is_empty() {
            self.send_acks(&ack_ids)?;
        }
        let (reply, rx) = channel();
        lock(&self.shared.pending).insert(message.msg_id, Pending { body, reply });
        self.write_frame(&frame)?;
        rx.recv().map_err(|_| Error::Closed)?
    }

    /// Sends a frame to the server under the writer lock.
    fn write_frame(&self, frame: &[u8]) -> Result<()> {
        lock(&self.shared.writer).send_frame(frame)
    }

    /// Acknowledges `ids` with a `msgs_ack`.
    fn send_acks(&self, ids: &[i64]) -> Result<()> {
        let mut writer = Writer::new();
        MsgsAck::Msgs_ack {
            msg_ids: ids.to_vec(),
        }
        .encode(&mut writer);
        let body = writer.into_vec();
        let frame = {
            let mut session = lock(&self.shared.session);
            let message = session.allocate_service();
            session.encode(message, &body, &mut SystemRandom)
        };
        self.write_frame(&frame)
    }
}

impl Drop for MuxClient {
    fn drop(&mut self) {
        // Closing the transport unblocks the reader's blocking read.
        (self.shutdown)();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

/// Locks a mutex, recovering from a poisoned lock.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Wraps `method` in `invokeWithLayer` at `layer`.
fn wrap_layer(layer: i32, method: Method) -> Vec<u8> {
    let mut writer = Writer::new();
    Method::InvokeWithLayer(Box::new(InvokeWithLayer {
        layer,
        query: Box::new(method),
    }))
    .encode(&mut writer);
    writer.into_vec()
}

/// Drains frames until the read side closes, routing each one.
fn reader_loop<R: ReadTransport>(
    mut read: R,
    session: &SharedSession,
    pending: &PendingMap,
    writer: &SharedWriter,
    handler: &SharedHandler,
) {
    while let Ok(frame) = read.recv_frame() {
        let (body, ack_frame) = {
            let mut session = lock(session);
            let Ok(decrypted) = session.decode(&frame) else {
                break;
            };
            let ids = session.take_acks();
            let ack_frame = if ids.is_empty() {
                None
            } else {
                let mut ack = Writer::new();
                MsgsAck::Msgs_ack { msg_ids: ids }.encode(&mut ack);
                let body = ack.into_vec();
                let message = session.allocate_service();
                Some(session.encode(message, &body, &mut SystemRandom))
            };
            (decrypted.body, ack_frame)
        };
        if let Some(frame) = ack_frame {
            let _ = lock(writer).send_frame(&frame);
        }
        route(&body, session, pending, writer, handler);
    }
}

/// Routes one decrypted body: a reply completes its waiter, an unsolicited frame
/// is offered to the update handler.
fn route(
    body: &[u8],
    session: &SharedSession,
    pending: &PendingMap,
    writer: &SharedWriter,
    handler: &SharedHandler,
) {
    let Ok(id) = Reader::new(body).peek_id() else {
        return;
    };
    match id {
        RPC_RESULT_TYPE_ID => {
            let Ok(result) = RpcResult::decode(body) else {
                return;
            };
            let Some(entry) = lock(pending).remove(&result.request_message_id) else {
                return;
            };
            let _ = entry.reply.send(decode_result(&result.result));
        }
        MESSAGE_CONTAINER_TYPE_ID => {
            let Ok(container) = MessageContainer::from_bytes(body) else {
                return;
            };
            for message in container.messages {
                route(&message.body, session, pending, writer, handler);
            }
        }
        GZIP_TYPE_ID => {
            if let Ok(gzip) = Gzip::decode(body) {
                route(&gzip.data, session, pending, writer, handler);
            }
        }
        BAD_SERVER_SALT_ID => {
            let mut decoder = ServiceDecoder::new(body, ServiceDecodeLimits::default());
            if let Ok(BadMsgNotification::Bad_server_salt {
                bad_msg_id,
                new_server_salt,
                ..
            }) = BadMsgNotification::decode(&mut decoder)
            {
                lock(session).set_salt(new_server_salt);
                resend(bad_msg_id, session, pending, writer);
            }
        }
        BAD_MSG_NOTIFICATION_ID => {}
        _ => {
            if let Some(updates) = decode_update(body)
                && let Some(handler) = lock(handler).as_mut()
            {
                handler(updates);
            }
        }
    }
}

/// Resends the request `bad_msg_id` under a fresh message id after a salt change.
fn resend(bad_msg_id: i64, session: &SharedSession, pending: &PendingMap, writer: &SharedWriter) {
    let Some(request_body) = lock(pending).get(&bad_msg_id).map(|p| p.body.clone()) else {
        return;
    };
    let (message, frame) = {
        let mut session = lock(session);
        let message = session.allocate_content();
        let frame = session.encode(message, &request_body, &mut SystemRandom);
        (message, frame)
    };
    {
        let mut pending = lock(pending);
        if let Some(previous) = pending.remove(&bad_msg_id) {
            pending.insert(
                message.msg_id,
                Pending {
                    body: request_body,
                    reply: previous.reply,
                },
            );
        }
    }
    let _ = lock(writer).send_frame(&frame);
}

/// Decodes a result payload into an [`InvokeResult`].
fn decode_result(payload: &[u8]) -> Result<InvokeResult> {
    let payload = ungzip(payload)?;
    if Reader::new(&payload).peek_id().ok() == Some(VECTOR_TYPE_ID) {
        return decode_vector(&payload).map(InvokeResult::Vector);
    }
    let mut decoder = Decoder::new(&payload, DecodeLimits::default());
    if let Ok(object) = Object::decode(&mut decoder) {
        return Ok(InvokeResult::Object(object));
    }
    let mut service = ServiceDecoder::new(&payload, ServiceDecodeLimits::default());
    match ServiceObject::decode(&mut service) {
        Ok(ServiceObject::RpcError(error)) => match *error {
            RpcError::Rpc_error {
                error_code,
                error_message,
            } => Err(Error::Rpc(rtd_error::Error::new(error_code, error_message))),
        },
        _ => Err(Error::Decode("unrecognised RPC result".to_owned())),
    }
}

/// Decodes a bare `Vector<T>` payload.
fn decode_vector(payload: &[u8]) -> Result<Vec<Object>> {
    let mut decoder = Decoder::new(payload, DecodeLimits::default());
    let count = decoder
        .take_vector_header()
        .map_err(|error| Error::Decode(error.to_string()))?;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(Object::decode(&mut decoder).map_err(|error| Error::Decode(error.to_string()))?);
    }
    Ok(items)
}

/// Ungzips `payload` when it is a `gzip_packed`.
fn ungzip(payload: &[u8]) -> Result<Vec<u8>> {
    if Reader::new(payload).peek_id().ok() == Some(GZIP_TYPE_ID) {
        let gzip = Gzip::decode(payload).map_err(|error| Error::Decode(error.to_string()))?;
        Ok(gzip.data)
    } else {
        Ok(payload.to_vec())
    }
}

/// Decodes `body` as updates, wrapping a bare update in `UpdateShort`.
fn decode_update(body: &[u8]) -> Option<Updates> {
    let mut decoder = Decoder::new(body, DecodeLimits::default());
    if let Ok(updates) = Updates::decode(&mut decoder) {
        return Some(updates);
    }
    let mut decoder = Decoder::new(body, DecodeLimits::default());
    match Update::decode(&mut decoder) {
        Ok(update) => Some(Updates::UpdateShort {
            update: Box::new(update),
            date: 0,
        }),
        Err(_) => None,
    }
}
