//! The multiplexed client: a reply completes its waiter while unsolicited
//! updates are delivered to the handler with no pending call.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rtd_bin::Writer;
use rtd_client::{ClientSession, DuplexStream, MuxClient, Transport};
use rtd_crypto::{
    AuthKey, EncryptedMessage, Key, MessageHeader, Side, SystemRandom, decrypt, encrypt,
};
use rtd_proto::RpcResult;
use rtd_tg::{Bool, HelpGetConfig, LAYER, Method, Object, Update, Updates};
use rtd_util::{Clock, SystemClock};

fn clock() -> Arc<dyn Clock + Send + Sync> {
    Arc::new(SystemClock)
}

/// Builds two authorization keys with the same 2048-bit value (client + server).
fn shared_keys() -> (AuthKey, AuthKey) {
    let bytes: [u8; 256] = rtd_crypto::random_bytes(256).try_into().expect("256 bytes");
    (
        Key::from_array(bytes).with_id(),
        Key::from_array(bytes).with_id(),
    )
}

/// An `UpdateShort` body, used as a preamble update.
fn update_body() -> Vec<u8> {
    let mut writer = Writer::new();
    Updates::UpdateShort {
        update: Box::new(Update::UpdateConfig),
        date: 0,
    }
    .encode(&mut writer);
    writer.into_vec()
}

/// The server side of the encrypted session (no exchange; a shared key).
struct Peer {
    auth_key: AuthKey,
    salt: i64,
    random: SystemRandom,
    msg_id: i64,
}

impl Peer {
    /// Encrypts and sends one server message.
    fn send(&mut self, stream: &mut DuplexStream, session_id: i64, seq_no: i32, body: Vec<u8>) {
        self.msg_id += 1;
        let header = MessageHeader {
            salt: self.salt,
            session_id,
            msg_id: self.msg_id,
            seq_no,
        };
        let frame = encrypt(
            &self.auth_key,
            &header,
            &body,
            Side::Server,
            &mut self.random,
        )
        .encode();
        stream.send_frame(&frame).expect("send");
    }
}

/// Answers the first request with two preamble updates around a `Bool` result,
/// then closes the connection.
fn spawn_peer(
    auth_key: AuthKey,
    salt: i64,
    server_stream: DuplexStream,
) -> std::thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut stream = server_stream;
        let mut peer = Peer {
            auth_key,
            salt,
            random: SystemRandom,
            msg_id: 0,
        };
        if let Ok(frame) = stream.recv_frame() {
            let message = EncryptedMessage::decode(&frame).expect("decode client frame");
            let decrypted = decrypt(&peer.auth_key, &message, Side::Client).expect("decrypt");
            let session_id = decrypted.header.session_id;
            // An update before the reply and one after it: the second proves
            // delivery with no pending call.
            peer.send(&mut stream, session_id, 1, update_body());
            let mut writer = Writer::new();
            Object::Bool(Box::new(Bool::BoolTrue)).encode(&mut writer);
            let body = RpcResult::new(decrypted.header.msg_id, writer.into_vec()).encode();
            peer.send(&mut stream, session_id, decrypted.header.seq_no, body);
            peer.send(&mut stream, session_id, 1, update_body());
        }
    })
}

#[test]
fn reply_and_unsolicited_updates_are_delivered() {
    let (client_key, server_key) = shared_keys();
    let salt = 1_234_567;
    let (client_stream, server_stream) = DuplexStream::pair();
    let server = spawn_peer(server_key, salt, server_stream);

    let (read, write) = client_stream.split();
    let session = ClientSession::new(client_key, 777, salt, clock());
    let mux = MuxClient::spawn(read, write, session, LAYER, || {});

    let seen = Arc::new(Mutex::new(0usize));
    let sink = Arc::clone(&seen);
    mux.set_update_handler(move |_updates| *sink.lock().expect("lock") += 1);

    let result = mux
        .invoke(Method::HelpGetConfig(Box::new(HelpGetConfig)))
        .expect("invoke");
    assert!(matches!(result, Object::Bool(_)));

    let deadline = Instant::now() + Duration::from_secs(5);
    while *seen.lock().expect("lock") < 2 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(*seen.lock().expect("lock"), 2, "both updates delivered");

    drop(mux);
    server.join().expect("server thread");
}
