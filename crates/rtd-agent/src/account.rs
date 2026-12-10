//! Account bootstrap: credentials, session persistence and login.
//!
//! Opens an authorized (or login-ready) connection to official Telegram on the
//! account's home datacenter, follows `*_MIGRATE_*` errors, and transfers
//! authorization to non-home datacenters on demand. The four login flows are
//! driven from here; the operation layer ([`crate::ops`]) then runs against the
//! connection.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rtd_client::calls::DhConfig;
use rtd_client::dcs::{Resolver as _, StaticResolver, migrate_target};
use rtd_client::storage::{FileStorage, Storage};
use rtd_client::uploader::Uploader;
use rtd_client::{
    Client, ClientSession, InitParams, MuxClient, SplitConnection, TcpTransport, connect_socket,
    connect_tcp, connect_tcp_split, split_socket,
};
use rtd_crypto::parse_rsa_public_keys;
use rtd_crypto::rsa::RsaPublicKey;
use rtd_crypto::{Key, random_bytes};
use rtd_exchange::ClientConfig;
use rtd_proto::CodecKind;
use rtd_tg::{
    AuthAuthorization, AuthImportLoginToken, AuthLoginToken, AuthSentCode, CodeSettings, InputFile,
    InputFileLocation, Method, Object, Updates, UploadFile, UploadGetFile, User,
};
use rtd_util::{Clock, SystemClock};

use crate::ops::Invoker;
use crate::proxy::Proxy;
use crate::{Error, Result};

/// The default authorization datacenter.
pub const DEFAULT_DC: i32 = 2;

/// Resolves the home datacenter id from `RTD_AGENT_DC`, defaulting to
/// [`DEFAULT_DC`].
#[must_use]
pub fn dc_from_env() -> i32 {
    env_i32(&["RTD_AGENT_DC"]).unwrap_or(DEFAULT_DC)
}

/// The public open-source TDesktop application id.
pub const TDESKTOP_API_ID: i32 = 17349;

/// The public open-source TDesktop application hash.
pub const TDESKTOP_API_HASH: &str = "344583e45741c457fe1862106095a5eb";

/// Serializes session-file access so concurrent connects cannot race on one file.
static STORAGE_LOCK: Mutex<()> = Mutex::new(());

/// The bundled official Telegram production RSA public keys.
pub const PROD_PUBLIC_KEYS: &str = "\
-----BEGIN RSA PUBLIC KEY-----
MIIBCgKCAQEAyMEdY1aR+sCR3ZSJrtztKTKqigvO/vBfqACJLZtS7QMgCGXJ6XIR
yy7mx66W0/sOFa7/1mAZtEoIokDP3ShoqF4fVNb6XeqgQfaUHd8wJpDWHcR2OFwv
plUUI1PLTktZ9uW2WE23b+ixNwJjJGwBDJPQEQFBE+vfmH0JP503wr5INS1poWg/
j25sIWeYPHYeOrFp/eXaqhISP6G+q2IeTaWTXpwZj4LzXq5YOpk4bYEQ6mvRq7D1
aHWfYmlEGepfaYR8Q0YqvvhYtMte3ITnuSJs171+GDqpdKcSwHnd6FudwGO4pcCO
j4WcDuXc2CTHgH8gFTNhp/Y8/SpDOhvn9QIDAQAB
-----END RSA PUBLIC KEY-----
-----BEGIN RSA PUBLIC KEY-----
MIIBCgKCAQEA6LszBcC1LGzyr992NzE0ieY+BSaOW622Aa9Bd4ZHLl+TuFQ4lo4g
5nKaMBwK/BIb9xUfg0Q29/2mgIR6Zr9krM7HjuIcCzFvDtr+L0GQjae9H0pRB2OO
62cECs5HKhT5DZ98K33vmWiLowc621dQuwKWSQKjWf50XYFw42h21P2KXUGyp2y/
+aEyZ+uVgLLQbRA1dEjSDZ2iGRy12Mk5gpYc397aYp438fsJoHIgJ2lgMv5h7WY9
t6N/byY9Nw9p21Og3AoXSL2q/2IJ1WRUhebgAdGVMlV1fkuOQoEzR7EdpqtQD9Cs
5+bfo3Nhmcyvk5ftB0WkJ9z6bNZ7yxrP8wIDAQAB
-----END RSA PUBLIC KEY-----
";

/// Telegram application credentials.
#[derive(Debug, Clone)]
pub struct Credentials {
    /// The application id.
    pub api_id: i32,
    /// The application hash.
    pub api_hash: String,
}

impl Credentials {
    /// Resolves credentials, preferring environment overrides over the bundled
    /// public TDesktop application.
    #[must_use]
    pub fn from_env() -> Self {
        let api_id = env_i32(&["RTD_AGENT_API_ID", "TG_API_ID", "TELEGRAM_API_ID"])
            .unwrap_or(TDESKTOP_API_ID);
        let api_hash = env_string(&["RTD_AGENT_API_HASH", "TG_API_HASH", "TELEGRAM_API_HASH"])
            .unwrap_or_else(|| TDESKTOP_API_HASH.to_owned());
        Self { api_id, api_hash }
    }
}

/// An account bound to a home datacenter with a persisted session.
pub struct Account {
    credentials: Credentials,
    storage: Box<dyn Storage>,
    session_path: PathBuf,
    keys: Vec<RsaPublicKey>,
    clock: Arc<dyn Clock + Send + Sync>,
    proxy: Option<Proxy>,
    home_dc: i32,
    home: Client<TcpTransport>,
    others: BTreeMap<i32, Client<TcpTransport>>,
}

impl Account {
    /// Opens an account, resuming the stored session when present.
    ///
    /// # Errors
    ///
    /// Returns an error when the keys cannot be parsed, the transport fails, the
    /// key exchange fails, or the session file is unreadable.
    pub fn connect(
        credentials: Credentials,
        session_path: impl Into<PathBuf>,
        home_dc: i32,
    ) -> Result<Self> {
        Self::connect_with(credentials, session_path, home_dc, None)
    }

    /// Opens an account, optionally routing every connection through `proxy`.
    ///
    /// # Errors
    ///
    /// Returns an error when the keys cannot be parsed, the transport fails, the
    /// key exchange fails, or the session file is unreadable.
    pub fn connect_with(
        credentials: Credentials,
        session_path: impl Into<PathBuf>,
        home_dc: i32,
        proxy: Option<Proxy>,
    ) -> Result<Self> {
        let session_path = session_path.into();
        let storage: Box<dyn Storage> = Box::new(FileStorage::new(&session_path));
        let keys = parse_rsa_public_keys(PROD_PUBLIC_KEYS)
            .map_err(|error| format!("parse production public keys: {error}"))?;
        let clock: Arc<dyn Clock + Send + Sync> = Arc::new(SystemClock);
        let existing = with_storage_lock(|| storage.load())?;
        let mut home = open_client(
            home_dc,
            &keys,
            existing.as_ref(),
            clock.clone(),
            proxy.as_ref(),
        )?;
        home.initialize(init_params(credentials.api_id))?;
        let account = Self {
            credentials,
            storage,
            session_path,
            keys,
            clock,
            proxy,
            home_dc,
            home,
            others: BTreeMap::new(),
        };
        account.persist()?;
        Ok(account)
    }

    /// Returns the home datacenter id.
    #[must_use]
    pub fn home_dc(&self) -> i32 {
        self.home_dc
    }

    /// Returns the session file path.
    #[must_use]
    pub fn session_path(&self) -> &Path {
        &self.session_path
    }

    /// Returns the credentials in use.
    #[must_use]
    pub fn credentials(&self) -> &Credentials {
        &self.credentials
    }

    /// Returns the home session snapshot for reopening or persistence.
    #[must_use]
    pub fn session_data(&self) -> rtd_client::SessionData {
        self.home.session_data()
    }

    /// Reports whether the session is authorized (`users.getUsers` self).
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error other than the unauthorized `401`.
    pub fn is_authorized(&mut self) -> Result<bool> {
        match self.raw_call(|client| client.self_user()) {
            Ok(_) => Ok(true),
            Err(rtd_client::Error::Rpc(error)) if error.code() == 401 => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    /// Returns the authorized account's user.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn self_user(&mut self) -> Result<User> {
        self.raw_call(Client::self_user).map_err(Into::into)
    }

    /// Registers a handler for unsolicited updates on the home connection.
    pub fn set_update_handler(&mut self, handler: impl FnMut(Updates) + Send + 'static) {
        self.home.set_update_handler(handler);
    }

    /// Reads one inbound frame without a pending call.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto or decode error.
    pub fn poll(&mut self) -> rtd_client::Result<Option<Updates>> {
        self.home.poll()
    }

    /// Requests future salts and advances the active salt, so a long-lived
    /// session survives salt rotation.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn refresh_salts(&mut self) -> rtd_client::Result<()> {
        self.home.request_future_salts(4)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0);
        self.home.advance_salts(now);
        Ok(())
    }

    /// Uploads `data` under `name`, returning the file reference to send.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn upload_file(&mut self, name: &str, data: &[u8]) -> Result<InputFile> {
        Uploader::new()
            .upload(&mut self.home, name, data)
            .map_err(|error| -> Error { Box::new(error) })
    }

    /// Downloads `size` bytes of `location` from datacenter `dc`, following
    /// `FILE_MIGRATE`.
    ///
    /// Requests use the client-compatible chunk ladder, because the server
    /// rejects an unaligned `limit` with `LIMIT_INVALID`.
    ///
    /// # Errors
    ///
    /// Returns a transport, RPC or decode error, or an error for an unsupported
    /// CDN redirect.
    pub fn download(
        &mut self,
        location: InputFileLocation,
        size: usize,
        dc: i32,
    ) -> Result<Vec<u8>> {
        if size == 0 {
            return Ok(Vec::new());
        }
        let part = chunk_size(size);
        let mut dc = dc;
        'route: loop {
            let client = self
                .client_for(dc)
                .map_err(|error| -> Error { Box::new(error) })?;
            let mut out: Vec<u8> = Vec::with_capacity(size.min(64 << 20));
            let mut offset: i64 = 0;
            while out.len() < size {
                let query = Method::UploadGetFile(Box::new(UploadGetFile {
                    flags: 0,
                    precise: false,
                    cdn_supported: false,
                    location: Box::new(location.clone()),
                    offset,
                    limit: part,
                }));
                match client.invoke(query) {
                    Ok(Object::UploadFile(file)) => match *file {
                        UploadFile::File { bytes, .. } => {
                            if bytes.is_empty() {
                                break;
                            }
                            offset += bytes.len() as i64;
                            out.extend_from_slice(&bytes);
                        }
                        UploadFile::FileCdnRedirect { .. } => {
                            return Err("upload.getFile returned a CDN redirect".into());
                        }
                    },
                    Err(rtd_client::Error::Rpc(error)) => {
                        if let Some(target) = migrate_target(&error) {
                            dc = target;
                            continue 'route;
                        }
                        return Err(rtd_client::Error::Rpc(error).into());
                    }
                    Err(error) => return Err(error.into()),
                    Ok(other) => {
                        return Err(format!(
                            "upload.getFile returned unexpected constructor {:#010x}",
                            other.type_id()
                        )
                        .into());
                    }
                }
            }
            out.truncate(size);
            return Ok(out);
        }
    }

    /// Sends a login code, following a phone migration to the account's DC.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn send_code(&mut self, phone: &str) -> Result<AuthSentCode> {
        let settings = default_settings();
        loop {
            let id = self.credentials.api_id;
            let hash = self.credentials.api_hash.clone();
            let result = self.home.send_code(phone, id, &hash, settings.clone());
            match result {
                Ok(sent) => return Ok(sent),
                Err(rtd_client::Error::Rpc(error)) => {
                    if let Some(target) = migrate_target(&error) {
                        self.switch_home(target)?;
                        continue;
                    }
                    return Err(rtd_client::Error::Rpc(error).into());
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Signs in with a code, following a phone migration.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn sign_in(
        &mut self,
        phone: &str,
        phone_code_hash: &str,
        code: &str,
    ) -> Result<AuthAuthorization> {
        loop {
            let result = self.home.sign_in(phone, phone_code_hash, Some(code));
            match result {
                Ok(authorization) => {
                    self.persist()?;
                    return Ok(authorization);
                }
                Err(rtd_client::Error::Rpc(error)) => {
                    if let Some(target) = migrate_target(&error) {
                        self.switch_home(target)?;
                        continue;
                    }
                    return Err(rtd_client::Error::Rpc(error).into());
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Completes two-factor sign-in (`account.getPassword` + `auth.checkPassword`).
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn check_password(&mut self, password: &[u8]) -> Result<AuthAuthorization> {
        let authorization = self.home.check_password(password)?;
        self.persist()?;
        Ok(authorization)
    }

    /// Authorizes a bot with a token (`auth.importBotAuthorization`).
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn bot_sign_in(&mut self, token: &str) -> Result<AuthAuthorization> {
        let id = self.credentials.api_id;
        let hash = self.credentials.api_hash.clone();
        let authorization = self.home.bot_sign_in(token, id, &hash)?;
        self.persist()?;
        Ok(authorization)
    }

    /// Exports a QR login token (`auth.exportLoginToken`).
    ///
    /// The returned [`rtd_client::LoginToken`] carries the `tg://login?token=`
    /// URL to render as a QR code.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn export_login_token(&mut self) -> Result<rtd_client::LoginToken> {
        let id = self.credentials.api_id;
        let hash = self.credentials.api_hash.clone();
        self.home
            .export_login_token(id, &hash, Vec::new())
            .map_err(Into::into)
    }

    /// Polls a scanned QR login token (`auth.importLoginToken`).
    ///
    /// Returns the authorization once the token has been scanned and confirmed,
    /// or `None` while it is still pending. A `loginTokenMigrateTo` answer
    /// switches the home datacenter and retries on the indicated one.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error; the RPC `SESSION_PASSWORD_NEEDED` when
    /// the account has a 2FA password.
    pub fn qr_login_status(&mut self, token: Vec<u8>) -> Result<Option<AuthAuthorization>> {
        self.import_login_token(token, 0)
    }

    /// Imports one login token, following at most a few datacenter migrations.
    fn import_login_token(
        &mut self,
        token: Vec<u8>,
        depth: u8,
    ) -> Result<Option<AuthAuthorization>> {
        if depth > 3 {
            return Err("too many login-token datacenter migrations".into());
        }
        let method = Method::AuthImportLoginToken(Box::new(AuthImportLoginToken { token }));
        match self.home.invoke(method) {
            Ok(Object::AuthLoginToken(result)) => match *result {
                AuthLoginToken::LoginTokenSuccess { authorization } => {
                    self.persist()?;
                    Ok(Some(*authorization))
                }
                AuthLoginToken::LoginToken { .. } => Ok(None),
                AuthLoginToken::LoginTokenMigrateTo { dc_id, token } => {
                    self.switch_home(dc_id)?;
                    self.import_login_token(token, depth + 1)
                }
            },
            // A token that expired before it was scanned is not an error: the
            // caller re-exports and renders a fresh one.
            Err(rtd_client::Error::Rpc(error))
                if error.is_type("AUTH_TOKEN_EXPIRED") || error.is_type("AUTH_TOKEN_INVALID") =>
            {
                Ok(None)
            }
            Err(error) => Err(Box::new(error)),
            Ok(other) => Err(format!(
                "auth.importLoginToken returned unexpected constructor {:#010x}",
                other.type_id()
            )
            .into()),
        }
    }

    /// Invokes one canonical-layer method, following `*_MIGRATE_*` errors.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        let mut dc = self.home_dc;
        loop {
            let client = self.client_for(dc)?;
            match client.invoke(method.clone()) {
                Ok(object) => return Ok(object),
                Err(rtd_client::Error::Rpc(error)) => {
                    if let Some(target) = migrate_target(&error) {
                        dc = target;
                        continue;
                    }
                    return Err(rtd_client::Error::Rpc(error));
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Invokes one canonical-layer method, following `*_MIGRATE_*` errors and
    /// returning a bare-vector result when present.
    ///
    /// # Errors
    ///
    /// Returns a transport or RPC error.
    pub fn invoke_raw(&mut self, method: Method) -> rtd_client::Result<rtd_client::InvokeResult> {
        let mut dc = self.home_dc;
        loop {
            let client = self.client_for(dc)?;
            match client.invoke_raw(method.clone()) {
                Ok(result) => return Ok(result),
                Err(rtd_client::Error::Rpc(error)) => {
                    if let Some(target) = migrate_target(&error) {
                        dc = target;
                        continue;
                    }
                    return Err(rtd_client::Error::Rpc(error));
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Persists the home session to disk.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn persist(&self) -> Result<()> {
        with_storage_lock(|| self.storage.store(&self.home.session_data()))?;
        Ok(())
    }

    /// Runs `op` against the home client, following `*_MIGRATE_*` errors.
    fn raw_call<T>(
        &mut self,
        mut op: impl FnMut(&mut Client<TcpTransport>) -> rtd_client::Result<T>,
    ) -> rtd_client::Result<T> {
        let mut dc = self.home_dc;
        loop {
            let client = self.client_for(dc)?;
            match op(client) {
                Ok(value) => return Ok(value),
                Err(rtd_client::Error::Rpc(error)) => {
                    if let Some(target) = migrate_target(&error) {
                        dc = target;
                        continue;
                    }
                    return Err(rtd_client::Error::Rpc(error));
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Fetches the call DH configuration (`messages.getDhConfig`).
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn fetch_dh_config(&mut self) -> Result<(DhConfig, Vec<u8>)> {
        rtd_client::calls::fetch_dh_config(&mut self.home)
            .map_err(|error| -> Error { Box::new(error) })
    }

    /// Places a call (`phone.requestCall`), committing to `g_a_hash`.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn request_call(
        &mut self,
        user: rtd_tg::InputUser,
        random_id: i32,
        g_a_hash: Vec<u8>,
        video: bool,
    ) -> Result<rtd_tg::PhonePhoneCall> {
        rtd_client::calls::request_call(&mut self.home, user, random_id, g_a_hash, video)
            .map_err(|error| -> Error { Box::new(error) })
    }

    /// Accepts an incoming call (`phone.acceptCall`) with `g_b`.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn accept_call(
        &mut self,
        peer: rtd_tg::InputPhoneCall,
        g_b: Vec<u8>,
    ) -> Result<rtd_tg::PhonePhoneCall> {
        rtd_client::calls::accept_call(&mut self.home, peer, g_b)
            .map_err(|error| -> Error { Box::new(error) })
    }

    /// Confirms a call's shared key (`phone.confirmCall`).
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    pub fn confirm_call(
        &mut self,
        peer: rtd_tg::InputPhoneCall,
        g_a: Vec<u8>,
        key_fingerprint: i64,
    ) -> Result<rtd_tg::PhonePhoneCall> {
        rtd_client::calls::confirm_call(&mut self.home, peer, g_a, key_fingerprint)
            .map_err(|error| -> Error { Box::new(error) })
    }

    /// Returns the client for `dc`, exporting/importing authorization on demand.
    fn client_for(&mut self, dc: i32) -> rtd_client::Result<&mut Client<TcpTransport>> {
        if dc == self.home_dc {
            return Ok(&mut self.home);
        }
        if !self.others.contains_key(&dc) {
            let client = match self.connect_other(dc) {
                Ok(client) => client,
                Err(_) => {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    self.connect_other(dc)?
                }
            };
            self.others.insert(dc, client);
        }
        self.others.get_mut(&dc).ok_or(rtd_client::Error::Closed)
    }

    /// Opens a fresh connection to `dc` and imports this session's authorization.
    fn connect_other(&mut self, dc: i32) -> rtd_client::Result<Client<TcpTransport>> {
        let exported = self.home.export_authorization(dc)?;
        let mut fresh = open_client(
            dc,
            &self.keys,
            None,
            self.clock.clone(),
            self.proxy.as_ref(),
        )?;
        fresh.initialize(init_params(self.credentials.api_id))?;
        fresh.import_authorization(exported.id, exported.bytes)?;
        Ok(fresh)
    }

    /// Switches the home datacenter while unauthorized (login-time migration).
    fn switch_home(&mut self, dc: i32) -> Result<()> {
        let mut fresh = open_client(
            dc,
            &self.keys,
            None,
            self.clock.clone(),
            self.proxy.as_ref(),
        )
        .map_err(|error| -> Error { Box::new(error) })?;
        fresh
            .initialize(init_params(self.credentials.api_id))
            .map_err(|error| -> Error { Box::new(error) })?;
        self.home = fresh;
        self.home_dc = dc;
        self.others.clear();
        Ok(())
    }
}

/// Connects a multiplexed client over a split transport, resuming `session_path`.
///
/// The session is established or verified with the synchronous client, then a
/// background-reader client is opened over a split plain transport, so unsolicited
/// updates are delivered and no call blocks the receive path.
///
/// # Errors
///
/// Returns a connection, exchange or initialization error.
pub fn connect_mux(
    credentials: &Credentials,
    session_path: impl Into<PathBuf>,
    home_dc: i32,
) -> Result<MuxClient> {
    connect_mux_with(credentials, session_path, home_dc, None).map(|(mux, _)| mux)
}

/// Connects a multiplexed client over a split transport, optionally through
/// `proxy`, resuming `session_path`, and returns it with the account connection
/// it was built from.
///
/// The returned [`Account`] is multi-datacenter and performs file transfers;
/// the [`MuxClient`] drives control calls and delivers background updates.
///
/// # Errors
///
/// Returns a connection, exchange or initialization error.
pub fn connect_mux_with(
    credentials: &Credentials,
    session_path: impl Into<PathBuf>,
    home_dc: i32,
    proxy: Option<Proxy>,
) -> Result<(MuxClient, Account)> {
    let account = Account::connect_with(credentials.clone(), session_path, home_dc, proxy.clone())?;
    let data = account.session_data();
    let resolver = StaticResolver::production();
    let endpoint = resolver
        .resolve(home_dc)
        .and_then(|datacenter| datacenter.endpoints.first())
        .cloned()
        .ok_or_else(|| format!("no known endpoint for datacenter {home_dc}"))?;
    let split = match proxy.as_ref() {
        None => connect_tcp_split(&endpoint.address, CodecKind::Intermediate),
        Some(proxy) => {
            let socket = crate::proxy::connect(&endpoint.address, proxy)
                .map_err(|error| -> Error { Box::new(error) })?;
            split_socket(socket, CodecKind::Intermediate)
        }
    }
    .map_err(|error| -> Error { Box::new(error) })?;
    let SplitConnection { read, write, close } = split;
    let auth_key = Key::from_array(data.auth_key).with_id();
    let session_id = i64::from_le_bytes(random_bytes(8).try_into().expect("eight bytes"));
    let clock: Arc<dyn Clock + Send + Sync> = Arc::new(SystemClock);
    let session = ClientSession::new(auth_key, session_id, data.salt, clock);
    let mux = MuxClient::spawn(read, write, session, rtd_tg::LAYER, move || close.close());
    mux.initialize(init_params(credentials.api_id))
        .map_err(|error| -> Error { Box::new(error) })?;
    Ok((mux, account))
}

impl Invoker for Account {
    fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
        Account::invoke(self, method)
    }

    fn upload_file(&mut self, name: &str, data: &[u8]) -> rtd_client::Result<InputFile> {
        Account::upload_file(self, name, data).map_err(into_client_error)
    }

    fn download(
        &mut self,
        location: InputFileLocation,
        size: usize,
        dc: i32,
    ) -> rtd_client::Result<Vec<u8>> {
        Account::download(self, location, size, dc).map_err(into_client_error)
    }
}

/// Recovers the typed client error from a boxed one, so an RPC error (for
/// example a flood wait) reaches the dispatch layer intact instead of becoming
/// an opaque string.
pub(crate) fn into_client_error(error: Error) -> rtd_client::Error {
    match error.downcast::<rtd_client::Error>() {
        Ok(client) => *client,
        Err(other) => rtd_client::Error::Unexpected(other.to_string()),
    }
}

/// Reports whether an error is the RPC `SESSION_PASSWORD_NEEDED`.
#[must_use]
pub fn is_password_needed(error: &Error) -> bool {
    if let Some(rtd_client::Error::Rpc(rpc)) = error.downcast_ref::<rtd_client::Error>() {
        return rpc.is_type("SESSION_PASSWORD_NEEDED");
    }
    false
}

/// Runs `op` while holding the process-wide session-storage lock.
fn with_storage_lock<T>(op: impl FnOnce() -> rtd_client::Result<T>) -> rtd_client::Result<T> {
    let _guard = STORAGE_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    op()
}

/// Builds a client for `dc`, resuming `existing` when present.
fn open_client(
    dc: i32,
    keys: &[RsaPublicKey],
    existing: Option<&rtd_client::SessionData>,
    clock: Arc<dyn Clock + Send + Sync>,
    proxy: Option<&Proxy>,
) -> rtd_client::Result<Client<TcpTransport>> {
    let resolver = StaticResolver::production();
    let endpoint = resolver
        .resolve(dc)
        .and_then(|datacenter| datacenter.endpoints.first())
        .cloned()
        .ok_or_else(|| {
            rtd_client::Error::Unexpected(format!("no known endpoint for datacenter {dc}"))
        })?;
    let transport = match proxy {
        None => connect_tcp(
            &endpoint.address,
            dc as u16,
            CodecKind::Intermediate,
            Some(&[]),
        )?,
        Some(proxy) => {
            let socket = crate::proxy::connect(&endpoint.address, proxy)?;
            connect_socket(socket, dc as u16, CodecKind::Intermediate, Some(&[]))?
        }
    };
    if let Some(data) = existing {
        let auth_key = Key::from_array(data.auth_key).with_id();
        let session_id = i64::from_le_bytes(random_bytes(8).try_into().expect("eight bytes"));
        return Ok(Client::new(
            transport, auth_key, session_id, data.salt, clock,
        ));
    }
    let config = ClientConfig {
        dc,
        temporary: false,
        expires_in: 0,
        public_keys: keys.to_vec(),
    };
    Client::connect(transport, &config, clock)
}

/// Returns `initConnection` device parameters.
fn init_params(api_id: i32) -> InitParams {
    InitParams {
        api_id,
        device_model: "rtd-agent".to_owned(),
        system_version: std::env::consts::OS.to_owned(),
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        system_lang_code: "en".to_owned(),
        lang_pack: String::new(),
        lang_code: "en".to_owned(),
    }
}

/// Returns login code settings with no special options.
fn default_settings() -> CodeSettings {
    CodeSettings {
        flags: 0,
        allow_flashcall: false,
        current_number: false,
        allow_app_hash: false,
        allow_missed_call: false,
        allow_firebase: false,
        unknown_number: false,
        logout_tokens: None,
        token: None,
        app_sandbox: None,
    }
}

/// Returns the largest valid chunk size not exceeding `size` (4 KiB … 512 KiB).
fn chunk_size(size: usize) -> i32 {
    const UNIT: usize = 4 << 10;
    const MAX: usize = 512 << 10;
    let mut part = UNIT;
    while part < MAX && part < size {
        part <<= 1;
    }
    i32::try_from(part).unwrap_or(MAX as i32)
}

/// Returns the first non-empty environment variable among `keys`.
fn env_string(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    })
}

/// Returns the first parseable environment variable among `keys`.
fn env_i32(keys: &[&str]) -> Option<i32> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .and_then(|value| value.trim().parse::<i32>().ok())
    })
}

#[cfg(test)]
mod tests {
    use super::{Credentials, TDESKTOP_API_HASH, TDESKTOP_API_ID, env_i32, env_string};

    #[test]
    fn missing_env_vars_are_ignored() {
        assert_eq!(env_string(&["RTD_AGENT_DEFINITELY_UNSET"]), None);
        assert_eq!(env_i32(&["RTD_AGENT_DEFINITELY_UNSET"]), None);
    }

    #[test]
    fn credentials_default_to_tdesktop() {
        // No RTD_AGENT/TG/TELEGRAM overrides are expected in the test env.
        let credentials = Credentials::from_env();
        if credentials.api_id == TDESKTOP_API_ID {
            assert_eq!(credentials.api_hash, TDESKTOP_API_HASH);
        }
    }
}
