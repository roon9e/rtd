//! MTProto 2.0 client runtime.
//!
//! Composes the workspace's sans-IO protocol crates into a client: a framed
//! transport, the requester authorization-key exchange, an encrypted session,
//! and RPC invocation at the canonical layer.
#![warn(missing_docs)]

pub mod ascii;
pub mod async_client;
pub mod auth;
pub mod calls;
pub mod cdn;
pub mod client;
pub mod constant;
pub mod dcs;
pub mod deeplink;
pub mod downloader;
pub mod entity;
pub mod env;
pub mod error;
pub mod fileid;
pub mod inline;
pub mod json;
pub mod keepalive;
pub mod manager;
pub mod markup;
pub mod md5;
#[cfg(feature = "media-webrtc")]
pub mod media;
pub mod members;
pub mod message;
pub mod middleware;
pub mod mux;
pub mod pagination;
pub mod peers;
pub mod pool;
pub mod qr;
pub mod rich;
pub mod secret;
pub mod session;
pub mod storage;
pub mod takeout;
pub mod tdesktop;
pub mod tdp;
pub mod thumbnail;
pub mod transport;
pub mod unpack;
pub mod updates;
pub mod uploader;
pub mod ws;

pub use async_client::AsyncClient;
pub use auth::{
    BotToken, ConstantPassword, Flow, HeldPassword, PasswordProvider, Status, default_code_settings,
};
pub use calls::{
    CallControl, CallError, CallState, DhConfig, GroupCall, MediaConnection, MediaEvents,
    SenderReport, TrackKind, accept_call, confirm_call, default_protocol, fetch_dh_config,
    g_a_hash, request_call,
};
pub use cdn::{
    CdnRedirect, CdnState, HashCache, HashWindow, VerifiedWindows, decrypt_in_place, verify_window,
};
pub use client::{Client, InitParams, InvokeResult};
pub use constant::TdlibPeerId;
pub use dcs::{
    DataCenter, DnsConfig, DnsError, Endpoint, Migration, Protocol, Resolver, StaticResolver,
    migrate_plan, migrate_target, parse_dns_config,
};
pub use deeplink::{Deeplink, DeeplinkError, PrivatePost, parse_private_post};
pub use downloader::Downloader;
pub use entity::{EntityBuilder, EntityKind, parse_html, parse_markdown, utf16_len};
pub use env::{ApiCredentials, api_credentials_from_env, parse_api_credentials};
pub use error::{Error, Result};
pub use fileid::{FileId, PhotoSizeSource, Type as FileType, from_document, from_photo};
pub use inline::{article, set_inline_bot_results};
pub use json::{
    JsonError, JsonValue, base64_decode, base64_encode, decode_method, decode_object, describe,
    encode_method, encode_object, format as format_object, parse as parse_json, rpc_error_json,
    type_id, type_name,
};
pub use keepalive::{Backoff, Keepalive, Reconnect};
pub use manager::{DcRouter, ReconnectingClient};
pub use markup::{
    InlineButton, ReplyButton, ReplyButtonKind, ReplyKeyboardOptions, bot_menu_commands,
    bot_menu_default, bot_menu_url, inline_keyboard, reply_keyboard, reply_keyboard_force_reply,
    reply_keyboard_hide,
};
#[cfg(feature = "media-webrtc")]
pub use media::WebRtcMedia;
pub use members::{ChannelMembers, Member, MemberStatus, fetch_members};
pub use message::{
    AudioSpec, InvoiceSpec, MediaOptions, PollSpec, RequestBuilder, TodoSpec, VenueSpec, VideoSpec,
    audio_media, build_send_media, build_send_media_group, build_send_media_with, delete_messages,
    dice_media, document_media, edit_message, edit_message_html, edit_message_with,
    edit_rich_message, forward_messages, game_media, gif_media, invoice_media, join_channel,
    paid_media, report, save_draft, send, send_audio, send_contact, send_dice, send_document,
    send_game, send_geo, send_gif, send_invoice, send_media, send_media_group, send_media_with,
    send_paid_media, send_photo, send_poll, send_sticker, send_story, send_todo, send_venue,
    send_video, send_webpage, set_typing, sticker_media, story_media, todo_media, venue_media,
    video_media, webpage_media,
};
pub use middleware::{Delay, FloodWait, Middleware, RateLimit, ThreadDelay, Trace, Tracer};
#[cfg(feature = "otel")]
pub use middleware::{OtelMetrics, OtelTracer};
pub use mux::MuxClient;
pub use pagination::{
    BlockedIter, DialogsIter, Hasher, HistoryIter, ParticipantsIter, PhotosIter, Query, QueryCache,
    SearchIter, cached, fetch_all, fetch_dialogs, fetch_featured_stickers, fetch_history,
    fetch_participants, fetch_search, for_each,
};
pub use peers::{
    Channel, Chat, MemoryPeerStorage, PeerKey, PeerKind, PeerManager, PeerStorage, PeerValue,
    ResolvedPeer, Supergroup, User,
};
pub use pool::{Connection, Pool, Router, SelectedKey, SessionOptions};
pub use qr::{LoginToken, drive_login, login_url};
pub use rich::RichMessage;
#[cfg(feature = "ntp")]
pub use rtd_util::NtpClock;
pub use secret::{SecretChat, SecretFileKey};
pub use session::{ClientSession, SaltStore, SessionData};
pub use storage::{FileStorage, ImportedSession, MemoryStorage, Storage, decode_telethon};
pub use takeout::TakeoutConfig;
pub use tdesktop::{Account as TdesktopAccount, TdesktopError, read as read_tdesktop};
pub use thumbnail::{ThumbnailError, expand as expand_thumbnail};
pub use transport::{
    ConnectionClose, DuplexReader, DuplexStream, DuplexWriter, Framed, ReadTransport, ReadWrite,
    Reader, SplitConnection, TcpTransport, Transport, WriteTransport, connect_socket, connect_tcp,
    connect_tcp_split, dial_tcp, split_socket,
};
pub use unpack::{messages, messages_from_updates, update_message};
pub use updates::{
    Action, Callbacks, ChannelDifference, Difference, Manager, MemoryStateStorage, PtsUpdate,
    PushResult, SequenceBox, State, StateStorage, fetch_channel_difference, fetch_difference,
    pts_update, qts_update, sort_by_pts,
};
pub use uploader::{ConcurrentUploader, NoProgress, Progress, Source, Uploader};
pub use ws::{WebSocketIo, connect_websocket};
