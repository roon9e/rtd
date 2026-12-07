# Changelog

## Unreleased

### Added

- `rtd-agent` crate: a non-GUI Telegram client with a JSON CLI (`rtd-tg`) and an MCP server
  (`rtd-tgmcp`) over one shared operation layer.
- Account bootstrap: credentials from env/config, file session, phone-code + 2FA and bot login,
  login-time `PHONE_MIGRATE`, authorization export/import for non-home DCs, and reconnect.
- Read operations: peer resolution, dialogs, history (incl. forum topics), topics, search,
  mentions, views, messages by id.
- Messaging: send (topic/reply/schedule/silent), edit, delete, forward, pin, read, typing, drafts,
  reactions, dice.
- Media: upload, download with `FILE_MIGRATE` routing, message-location extraction.
- Chats/admin: create group/channel, join/leave/delete, title, promote, ban/kick, participants,
  admin log, slow mode, forum toggle, delete-history, archive.
- Contacts/profile: get/search/add/delete, block/unblock, common chats, profile, username.
- Topics, stories, bots/inline, business, digests (catch-up cursor + export).
- Calls: `phone.discardCall`, group-call join/leave; account-level DH call setup.
- Gifts: catalog, options, saved gifts, unique (NFT) gifts, collections.
- MCP `tools/call` dispatch for every registered tool, with read-only/destructive annotations.
- Universal method access: `tl.call`, the `rtd-tg call` command and an MCP tool invoke any Telegram
  method from named JSON (`{"@type": ...}` for nested values) through the new `rtd-json` bridge,
  with no TL wire details.
- SOCKS5/`socks5h` egress (`SOCKS5_PROXY`/`RTD_AGENT_PROXY`), threaded through the account and
  runtime connections.
- QR login (`rtd-tg login qr`): terminal QR plus a self-refreshing browser QR page
  (`RTD_AGENT_QR_HTML`), polls, follows datacenter migrations, and completes 2FA from
  `RTD_AGENT_2FA`.
- `rtd-client::transport::connect_socket`/`split_socket`, additive helpers for framing a
  self-dialed (for example proxied) TCP stream.
- Offline API discovery: `tl.methods` (search) and `tl.describe <type>` MCP tools plus
  `rtd-tg methods`/`describe`, backed by the generated `rtd-json` schema, so an agent can find the
  right method and fields without external knowledge.
- Bare-vector results: `Invoker`/the runtime now surface `rtd_client::InvokeResult`, so methods like
  `users.getUsers` work; `tl.call` renders named JSON for objects and vectors (no base64).
- 2FA management: `account.getPasswordSettings` and `account.updatePasswordSettings` with a
  client-side SRP proof and new verifier (`password-settings`, `set-password`, `remove-password`).
- Session import: `login import-telethon` (StringSession) and `login import-tdata` (Telegram
  Desktop), plus a configurable home datacenter (`RTD_AGENT_DC`).
- Profile/chat photos: `set-profile-photo`, `set-channel-photo`, `set-chat-photo` from an uploaded
  file (`photos.uploadProfilePhoto`, `channels.editPhoto`, `messages.editChatPhoto`).
- URL media: `messages.sendUrl` (server-side fetch via `InputMediaPhotoExternal`/
  `InputMediaDocumentExternal`), CLI `send-url`, MCP tool.
- Web apps: `messages.requestWebView`/`requestSimpleWebView`/`prolongWebView`
  (`web-view`/`simple-web-view`/`prolong-web-view`).
- Business setters: intro, location, work hours, greeting and away message
  (`account.updateBusiness*`).
- Games and mini-apps: `messages.sendGame` (`send-game`) and `messages.requestAppWebView`
  (`app-web-view`).
- Secret-chat files: `rtd_client::SecretFileKey` (AES-256-IGE file cipher + md5 fingerprint) and
  `messages.sendEncryptedFile`.
- Pagination and digests: `channels.getParticipants --offset` and `channels.getAdminLog
  --max-id/--min-id`; an `unread-summary` command aggregating per-dialog unread state.
- Internal wallet and gift sending: `wallet.getState`/`getTransactions`/`sendTransfer` and
  `payments.checkCanSendGift`/`sendGift`/`sendGiftResale` (a third-party script composes the
  receive-GRAM → send-gift policy from these plus the forwarded updates).
- Robustness and records: flood-wait errors surface as structured `{"retry_after":N}`, the MCP
  server reconnects after a transport error, and `records`/`messages.records` render curated
  message JSON (id, ISO-8601 date, names, media kind, reply, forward).
- Private chat links: `t.me/c/<channel_id>[/<post_id>]` and
  `tg://privatepost?channel=..&post=..` parse and resolve as a peer target anywhere a peer is
  accepted (the access hash is looked up from the account's dialogs); `messages.fromLink` /
  `message-link` fetches the exact post a link points at as a curated record.
- Proxy egress timeouts: the SOCKS5 connect and handshake are bounded (20s), so a dead proxy or
  region fails fast instead of hanging a tool call indefinitely; curated records skip
  empty/service messages instead of emitting `null`.
- MCP tool input schemas: every tool now publishes a JSON Schema of its arguments (name, JSON
  type, required) via `rtd_agent::schema::tool_args`, so an agent can call a tool in one step
  without discovering raw TL methods.
- Wired the ten previously-unhandled tools: `messages.sendMedia` (dice),
  `stories.sendStory` (URL media), `messages.requestEncryption`/`acceptEncryption`/
  `sendEncrypted`/`sendEncryptedService`/`sendVote` (secret chat and polls, byte arguments as
  base64), `bots.setBotCommands`/`setBotMenuButton`, and `payments.getStarsRevenueWithdrawalUrl`
  (SRP proof built from a password).
- Notifications, full user and stats: `account.getNotifySettings`/`updateNotifySettings` (mute),
  `users.getFullUser`, and `stats.getBroadcastStats`/`getMegagroupStats`.
- Invite links and join requests: `messages.exportChatInvite`/`getExportedChatInvites`/
  `getExportedChatInvite`/`editExportedChatInvite`/`deleteExportedChatInvite`/`importChatInvite`/
  `checkChatInvite`/`getChatInviteImporters`/`hideChatJoinRequest`/`hideAllChatJoinRequests`.
- Scheduled messages: `messages.getScheduledHistory`/`getScheduledMessages`/
  `sendScheduledMessages`/`deleteScheduledMessages`.
- Poll and location media sends: `messages.sendPoll` (via `messages.sendMedia`), `sendGeo`,
  `sendVenue`, `sendContact`.
- Chat description (`messages.editChatAbout`) and misc reads: `account.getPassword` (2FA state),
  `help.getAppConfig`/`getNearestDc`/`getCdnConfig`, `messages.getPinnedDialogs`,
  `channels.getFullChannel`, `messages.getFullChat`/`getMessageEditData`, `photos.getUserPhotos`,
  `messages.getPeerDialogs`, and stickers (`messages.getStickerSet`/`getAllStickers`/
  `searchStickerSets`).

### Library

- `rtd-client::mux::MuxClient`: a multiplexed client with a background reader thread, a pending
  request map, ack flushing and `bad_server_salt` recovery, so updates are delivered without a
  pending call and calls do not block the receive path.
- `rtd-client::deeplink::parse_private_post`/`PrivatePost` and
  `PeerManager::resolve_private_channel`/`channel_from_entities`: additive parsing and
  cache-then-dialogs resolution of a private channel id, without changing the existing
  `Deeplink` API.
- `rtd-client::transport::{connect_tcp_split, SplitConnection, ConnectionClose}` for a plain split
  connection.
