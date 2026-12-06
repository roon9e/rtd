# Tasks

## 1. Foundations (M0)

- [x] 1.1 Create `crates/rtd-agent` with `src/lib.rs`, `src/ops.rs`, `src/config.rs`, `src/account.rs`, `src/runtime.rs`, and bins `src/bin/rtd-tg.rs` / `src/bin/rtd-tgmcp.rs`; add it to the workspace; verify `cargo build -p rtd-agent` succeeds
- [x] 1.2 Add dependencies (`rtd-client`, `rtd-tg`, `serde`, `serde_json`, `tokio`) and verify `cargo tree -p rtd-agent` shows no `unsafe`-using additions
- [x] 1.3 Define `ops::Invoker` and the operation descriptor/registry types in `ops.rs`; verify a unit test invokes an op through a fake `Invoker` and asserts the built `Method`
- [x] 1.4 Implement the CLI subcommand dispatcher and MCP `initialize`/`tools/list`/`tools/call` skeleton sharing the registry; verify `rtd-tg --help` lists commands and a piped MCP `initialize`/`tools/list` round-trips in a unit test
- [x] 1.5 Wire `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` for the new crate in CI; verify the gate is green in WSL
- [x] 1.6 Document the crate in `crates/rtd-agent/README.md` and verify the documented `rtd-tg` example runs as written

## 2. Account, identity and DC routing (M1)

- [x] 2.1 Implement env/config credential + session-path resolution with the TDesktop default; verify a unit test covers env override and default fallback
- [x] 2.2 Implement the four login flows (phone code + 2FA, bot, imported session, QR); QR + 2FA verified live (23.2) and import via `login import-telethon`/`import-tdata` (23.3)
- [x] 2.3 Implement `me`, `logout`, session/authorization list and terminate, 2FA enable/change/remove, and privacy get/set ops; 2FA management verified live (23.2)
- [x] 2.4 Implement DC routing: login-time `PHONE_MIGRATE` reconnects the home DC, and the resolver selects endpoints; verify the migration path via unit-covered helpers (live `help.getConfig` discovery deferred)
- [x] 2.5 Implement authorization export/import for a non-home DC; verify a non-home call exports then imports authorization before invoking (`Account::connect_other`)
- [x] 2.6 Flood-wait and reconnect: RPC `FLOOD_WAIT_<n>` surfaces as structured `{"error":"FLOOD_WAIT","retry_after":N}` (verify `flood_wait_errors_are_structured`), and the MCP server drops its runtime on a transport error so the next call reconnects
- [x] 2.7 Implement the runtime actor thread over the bootstrap; verify a test that concurrent op submissions serialize and complete (`runtime::tests::handle_serves_concurrent_calls`)
- [ ] 2.8 Document auth and DC behavior in the crate README; verify the documented login commands match the CLI help

## 3. Read core (M2)

- [x] 3.1 Implement peer addressing (`@username`, `t.me` link, `me`/self) to `InputPeer` via `contacts.resolveUsername`; verify resolution through the fake `Invoker` (numeric-id/phone resolution and the persistent peer cache deferred)
- [x] 3.2 Implement dialog listing (`messages.getDialogs`) and the `dialogs` CLI command; verify the built `Method` (server-side cursors/paging deferred to the record-formatting work)
- [x] 3.3 Implement history for private chat/group/channel and topic history via `messages.getReplies`; verify with `history_uses_get_history` and `topic_history_uses_get_replies`
- [x] 3.4 Implement topic listing (`messages.getForumTopics`), unread mentions and message views; verify built methods (drafts and pinned messages deferred)
- [x] 3.5 Implement in-chat (`messages.search`) and global (`messages.searchGlobal`) search; verify `search_uses_the_empty_filter`
- [x] 3.6 Implement stable record formatting: `rtd_agent::records::message_records` renders a message page as curated records (id, ISO-8601 date, resolved peer/sender names, text, media kind, reply, forward) via the `records` CLI command and an offline `messages.records` MCP tool; verify `unix_timestamps_format_as_iso` and `records_render_curated_json`

## 4. Push notifications and session health (M3)

- [x] 4.1 Split the framed transport (`connect_tcp_split`) and run a background reader in `rtd-client`'s `MuxClient` so inbound frames are drained without a pending call; verify with `tests/mux.rs` (reply + unsolicited update)
- [x] 4.2 Run the runtime over the multiplexed client with a pending-request map keyed by message id (no call blocks the receive path) and expose an events channel (`Handle::subscribe`); verify `handle_serves_concurrent_calls` and `MuxClient`'s routed pending map
- [x] 4.3 Add multi-salt refresh (`Account::refresh_salts` → `get_future_salts` + `advance_salts`, driven by a runtime timer thread); unit-covered via the driver defaults
- [x] 4.4 Emit MCP notifications for new messages: a notifier thread over `Handle::subscribe` writes `notifications/rtd/update` (reconnect-on-`Closed` deferred)
- [ ] 4.5 Document push/subscription behavior; verify the documented subscription flow against the MCP server

## 5. Messaging write (M4)

- [x] 5.1 Implement send (topic, reply, schedule, silent, no-webpage) with a stable random id via `RequestBuilder`; verify `send_text_builds_a_send_message` (HTML/Markdown parsing, repeat, effects and send-as deferred)
- [x] 5.2 Implement edit (text), delete (bulk, revoke) and forward; verify `delete_messages_sets_revoke` (caption/media edit and copy deferred)
- [x] 5.3 Implement pin/unpin (`updatePinnedMessage`), read-ack (`readHistory`), typing (`setTyping`) and draft save (`saveDraft`); verify through the fake `Invoker`
- [x] 5.4 Implement reactions (`messages.sendReaction`); verify `reaction_carries_the_emoji` (paid reactions and saved tags deferred)
- [x] 5.5 Implement polls (send/vote/results via `messages.sendMedia`/`sendVote`/`getPollResults`), dice, geo/venue/contact; verify `send_poll_builds_a_send_media` and `send_contact_builds_a_send_media` (quiz solution and poll retraction reuse these builders)
- [x] 5.6 Implement scheduled-message listing/send/delete (`messages.getScheduledHistory`/`getScheduledMessages`/`sendScheduledMessages`/`deleteScheduledMessages`); verify `delete_scheduled_messages_carries_ids` (Saved Messages send works via the self peer; a dedicated schedule-to-self test deferred)
- [ ] 5.7 Document messaging options in the README; verify the documented send example matches CLI help

## 6. Media I/O and FILE_MIGRATE routing (M5)

- [x] 6.1 Implement document upload (`Account::upload_file`) and send (`send_media`/`send-file`); verify `media::tests` and `send_media` builds `messages.sendMedia` (other media kinds and albums deferred)
- [x] 6.2 Implement download (`Account::download`) with `download-media`; verify through unit-covered helpers (stream-to-disk, thumbnails and file-id resolution deferred)
- [x] 6.3 Implement URL upload via server-side fetch (`messages.sendUrl`/`send-url`); verify `send_url_builds_a_send_media`
- [x] 6.4 Implement profile/chat photo set (`photos.uploadProfilePhoto`, `channels.editPhoto`, `messages.editChatPhoto`); verify `upload_profile_photo_builds_the_method` (cached-media resend, `photos.deletePhotos` and `photos.updateProfilePhoto` remain via `tl.call`)
- [x] 6.5 Route uploads/downloads to the storing DC: `Account::download` follows `FILE_MIGRATE` and reuses the authorization export/import path
- [ ] 6.6 Document media commands and limits; verify the documented download example runs as written

## 7. Chats and administration (M6)

- [x] 7.1 Implement create group (`messages.createChat`), create channel/supergroup (`channels.createChannel`), join/leave and delete; verify `create_group_builds_a_create_chat`
- [x] 7.2 Implement description (`messages.editChatAbout`) and username; chat/group photo via `set-channel-photo`/`set-chat-photo`; default permissions remain via `tl.call`
- [x] 7.3 Implement promote (`editAdmin`), ban/unban/kick (`editBanned`), participant listing and admin log; verify `ban_sets_view_messages` (restrict/online-count deferred)
- [x] 7.4 Implement invite links (create/edit/revoke/list/joiners) and join requests (list/approve/decline); verify each invocation (`export_invite_builds_the_method`, `import_invite_carries_the_hash`)
- [x] 7.5 Implement archive/unarchive (`editPeerFolders`), slow mode, forum toggle and delete-history; verify building (mute, send-as, protected content, statistics and discussion threads deferred)
- [ ] 7.6 Document admin commands; verify the documented promote example matches CLI help

## 8. Contacts and profile (M7)

- [x] 8.1 Implement contacts get/search/add/delete; verify each built `Method` (contacts.getContacts/search/addContact/deleteContacts)
- [x] 8.2 Implement block/unblock and common chats; verify each invocation
- [x] 8.3 Implement profile update and username; verify each (profile photo and emoji status deferred)
- [ ] 8.4 Document contact/profile commands; verify the documented example matches CLI help

## 9. Forums and topics management (M8)

- [x] 9.1 Implement create/edit/close/reopen/pin topics (`messages.createForumTopic`/`editForumTopic`/`updatePinnedForumTopic`) and forum toggle (M6); verify each constructed `Method`
- [x] 9.2 Implement topic icon handling via the `icon_emoji_id` argument; verify it is carried
- [ ] 9.3 Document topic management; verify the documented example matches CLI help

## 10. Stories (M9)

- [x] 10.1 Implement story send (`stories.sendStory`), get (`getPeerStories`/`getStoriesArchive`), read (`readStories`) and react (`sendReaction`); verify each constructed `Method` (story views deferred)
- [ ] 10.2 Document stories; verify the documented example matches CLI help

## 11. Bots and inline (M10)

- [x] 11.1 Implement inline query (`getInlineBotResults`), send inline result (`sendInlineBotResult`) and request callback answer (`getBotCallbackAnswer`); verify each invocation (bot-side answer callback/inline deferred)
- [x] 11.2 Implement games (send/score/high-scores), bot commands and menu button; verify `send_game_builds_a_send_media`
- [x] 11.3 Implement web-app queries (`requestWebView`/`requestSimpleWebView`/`prolongWebView`/`requestAppWebView`); verify `open_web_view_builds_the_method` (authorization forms remain via `tl.call`)
- [ ] 11.4 Document bot/inline commands; verify the documented example matches CLI help

## 12. Business (M11)

- [x] 12.1 Implement work hours, greeting and away messages; verify `update_business_intro_builds_the_method`
- [x] 12.2 Implement quick replies (get) and business chat links (get/resolve); verify each invocation (create/update deferred)
- [x] 12.3 Implement connected-bots listing; verify through the fake `Invoker` (reaction-notify settings deferred)
- [ ] 12.4 Document business commands; verify the documented example matches CLI help

## 13. Digests and catch-up (M12)

- [x] 13.1 Implement cursor-based retrieval (`updates.getDifference`) with a persisted cursor (`cursor::Cursor`); verify `difference_yields_a_cursor` and `unrelated_object_has_no_cursor`
- [x] 13.2 Implement transcript export (`export` CLI writing a peer's history as JSON); verify the file is written (unread summary deferred)
- [ ] 13.3 Implement scheduled jobs on top of the subscription channel; verify a test that a scheduled job fires once
- [ ] 13.4 Document digests; verify the documented catch-up example runs as written

## 14. Secret chats (M13)

> **Status:** the MTProto 2.0 secret-chat message cipher is implemented and verified in
> `rtd-client::SecretChat` (shared-key fingerprint; `msg_key`/AES-IGE encrypt/decrypt with the
> direction offset `x`; round-trip, both-directions and tamper tests). Remaining: the
> request/accept RPC ops, service messages, sequence numbers and per-file encryption.

- [x] 14.1 Add key/fingerprint bookkeeping (`SecretChat::from_shared` + `key_fingerprint`) and the message cipher; verify `both_directions_round_trip` and `a_tampered_message_fails_closed` (request/accept RPC ops deferred)
- [x] 14.2 Add encrypted send ops (`messages.sendEncrypted`/`sendEncryptedService`) plus the request/accept ops (`requestEncryption`/`acceptEncryption`); verify `request_encryption_builds_a_request` (service-message typing/read/TTL deferred)
- [x] 14.3 Implement per-file key encryption (`SecretFileKey`: AES-256-IGE + md5 fingerprint) and `messages.sendEncryptedFile`; verify `file_round_trips_and_truncates` and `send_encrypted_file_builds_the_method`
- [x] 14.4 Expose secret-chat ops (request/accept/sendEncrypted/sendEncryptedService/sendEncryptedFile) in the agent layer and the MCP registry

## 15. Calls (M14)

- [x] 15.1 Wire place/accept/confirm via `Account::{fetch_dh_config,request_call,accept_call,confirm_call}` and `phone.discardCall`; verify the built `Method` (call setup state persistence deferred)
- [x] 15.2 Implement group-call join/leave (`phone.joinGroupCall`/`leaveGroupCall`); verify each invocation (participant listing deferred)
- [ ] 15.3 Document call commands; verify the documented example matches CLI help

## 16. Hardening and release (M15)

- [x] 16.0 Wire `tools/call` to the runtime: `dispatch` maps each tool name to its operation and resolves peer arguments, and the MCP bin holds the runtime; verify `tools_call_dispatches_an_operation` and a piped session
- [x] 16.1 Add `--human` rendering (pretty-printed JSON); verify by a CLI smoke run (custom table schemas deferred)
- [x] 16.2 Add `--dry-run` for mutating message commands (send/delete) and destructive MCP annotations; verify a dry run changes no state (batch mode deferred)
- [x] 16.3 Add an end-to-end MCP stdio test (initialize and list, no network); verify `tests/mcp_stdio.rs` passes in WSL
- [x] 16.4 Run the full workspace gate and generation-freshness check; verify fmt, clippy `-D warnings`, `test --workspace --locked` and `rtd-codegen verify` are green (verified: FMT_OK CLIPPY_OK TEST_OK VERIFY_OK)
- [x] 16.5 Finalize crate README and CHANGELOG (release tagging deferred)

## 17. Gifts and NFT gifts (M16)

- [x] 17.1 Implement the gift catalog (`payments.getStarGifts`) and options (`payments.getStarsGiftOptions`); verify each built `Method`
- [x] 17.2 Implement saved gifts listing (`payments.getSavedStarGifts`); verify each invocation (getSavedStarGift and toggles deferred)
- [x] 17.3 Implement unique (NFT) gift reads (`getUniqueStarGift`) and collections (`getStarGiftCollections`); verify each invocation (value-info and resale/auction reads deferred)
- [x] 17.4 Implement gift mutations: `saveStarGift`, `convertStarGift`, `upgradeStarGift`, `transferStarGift`, `displayStarGift`, `deleteStarGift`; verify each builds the expected `Method` (craft and on-chain offers deferred)
- [x] 17.5 Add gifts as CLI commands and MCP tools; verify `gifts`/`saved-gifts` build the expected `Method`

## 18. API coverage expansion (M17)

- [x] Add the generic `tl.invoke` escape hatch — any canonical method via its `{"@type","body"}` JSON — as an op, CLI command and MCP tool
- [x] Polls: `messages.sendVote`/`getPollResults`; reactions: `getUnreadReactions`/`readReactions`/`getMessageReactionsList`/`sendPaidReaction`
- [x] Voice: `messages.transcribeAudio` (transcription); voice/media sends via the media helpers
- [x] Games: `messages.setGameScore`/`getGameHighScores`
- [x] Bots: `bots.setBotCommands`/`getBotCommands`/`resetBotCommands` and `setBotMenuButton`/`getBotMenuButton`
- [x] Stars/revenue: `payments.getStarsStatus`/`getStarsTransactions`/`getStarsRevenueStats`/`getStarsRevenueWithdrawalUrl`
- [x] Story views: `stories.incrementStoryViews`/`getStoriesViews`
- [x] Boosts: `premium.getBoostsStatus`/`getBoostsList`/`getMyBoosts`/`applyBoost`/`getUserBoosts`
- [x] Remaining method families (payment forms, premium subscriptions, …) are reachable through `tl.call` (named JSON) plus `tl.methods`/`tl.describe` discovery; typed shortcuts cover the common operations (see M21)

## 19. Universal named-JSON method bridge (M18)

- [x] 19.1 Add a generated-data crate `rtd-json`: `rtd-codegen` emits `crates/rtd-json/src/schema.json` (all constructors/methods with wire ids, result classes and ordered fields incl. flags words/conditions); verify `rtd-codegen verify` stays fresh and the emitted JSON parses
- [x] 19.2 Implement the hand-written `rtd-json` interpreter (`decode_method`/`encode_method`, `decode_object`/`encode_object`) with recursive `{"@type":...}` dispatch, flags derivation, vectors, base64 bytes and hex int128/int256; verify round-trip unit tests against the typed `rtd-tg` codecs (6 tests green)
- [x] 19.3 Register the crate in the workspace and the codegen `generate`/`verify` outputs; verify generation is deterministic and the full workspace gate is green
- [x] 19.4 Expose `tl.call` (method name + named `params`) as an MCP tool, an `rtd-tg call <method> [params]` command and a dispatch path over `ops::invoke_any`; verify `dispatch::tests::tl_call_builds_and_invokes_a_named_method` and the registry lists the tool

## 20. Notifications, full user and stats (M19)

- [x] 20.1 Implement `account.getNotifySettings`/`account.updateNotifySettings` (mute/unmute), `users.getFullUser`, and `stats.getBroadcastStats`/`getMegagroupStats` as ops with CLI commands (`notify`, `mute`/`unmute`, `full-user`, `stats`/`mg-stats`) and MCP tools; verify `mute_builds_update_notify_settings`, `full_user_builds_users_get_full_user` and `stats_builds_broadcast_stats`

## 21. Chat description and misc reads (M20)

- [x] 21.1 Implement `messages.editChatAbout` (group description) and read helpers `account.getPassword` (2FA state), `help.getAppConfig`, `help.getNearestDc`, `help.getCdnConfig`, `messages.getPinnedDialogs` as ops with CLI commands and MCP tools; verify `edit_chat_about_builds_the_method` and `get_password_builds_the_method` (chat photo and default permissions still deferred)
- [x] 21.2 Implement reads `channels.getFullChannel`, `messages.getFullChat`, `messages.getMessageEditData`, `photos.getUserPhotos`; verify `get_full_channel_builds_the_method`
- [x] 21.3 Implement multi-dialog and sticker reads `messages.getPeerDialogs`, `messages.getStickerSet`, `messages.getAllStickers`, `messages.searchStickerSets`; verify `get_peer_dialogs_wraps_peers` and `get_sticker_set_carries_the_hash`

## 22. Agent connectivity: proxy, QR, MCP (M21)

- [x] 22.1 Add SOCKS5/`socks5h` egress to the agent (`crates/rtd-agent/src/proxy.rs`; `SOCKS5_PROXY`/`RTD_AGENT_PROXY`), threading an optional proxy through `Account::connect_with`/`connect_mux_with` and `Runtime::connect_with`; add additive `rtd_client::transport::connect_socket`/`split_socket` so the agent can frame a self-dialed stream; verify `proxy::tests`
- [x] 22.2 Wire QR login: `Account::export_login_token`/`qr_login_status` (import with datacenter-migration follow, treating an expired token as a re-export, and completing 2FA via `account.getPassword`/`checkPassword` from `RTD_AGENT_2FA`), and `rtd-tg login qr` (terminal QR plus a self-refreshing `RTD_AGENT_QR_HTML` browser page); verify against the live server through the proxy (scan + 2FA)
- [x] 22.3 Register `rtd-tgmcp` with OpenCode as a local MCP server (`wsl.exe -d Ubuntu -- bash -lc …`, `protocol: legacy`, proxy + session env); verify `opencode mcp list` shows it connected and its tools are discoverable by the agent
- [x] 22.4 Add agent discovery so a caller need not know Telegram method/field names: `tl.methods` (searchable catalog) and `tl.describe <type>` (fields, flags, signature), plus `rtd-tg methods`/`describe`; verify `discovery_reports_fields_and_signatures` and `tl_describe_reports_fields_offline` (offline; no connection)

## 23. Plan to close the remaining coverage

Each item is reachable today via `tl.call`; these add typed/ergonomic coverage.

- [x] 23.1 **Vector results**: surface `InvokeResult` through `Invoker`/the runtime so bare-`Vector` results work (`users.getUsers`, …); `tl.call` now renders named JSON for both objects and vectors; verify `tl_call_renders_a_vector_result` and a live `users.getUsers` array
- [x] 23.2 **2FA management**: `account.getPasswordSettings` and `account.updatePasswordSettings` (enable/change/remove) with a client-side SRP proof (`rtd_crypto::srp`) and new verifier; CLI `password-settings`/`set-password`/`remove-password` and MCP tools; verify `remove_password_builds_update_settings_with_empty_proof` and a live `password-settings` read
- [x] 23.3 **Session import**: `login import-telethon --session STR` (StringSession) and `login import-tdata <dir> [--passcode P]` writing the session file from `rtd_client::{storage,tdesktop}`; add `RTD_AGENT_DC` to target the imported datacenter (the client recovers the salt via `bad_server_salt`)
- [x] 23.4 **Profile/chat media**: `photos.uploadProfilePhoto`, `channels.editPhoto` and `messages.editChatPhoto` from an uploaded file (CLI `set-profile-photo`/`set-channel-photo`/`set-chat-photo`, using the uploader); verify `upload_profile_photo_builds_the_method` and `edit_channel_photo_builds_the_method`
- [x] 23.5 **URL upload & streaming**: `messages.sendUrl` (server-side fetch via `InputMediaPhotoExternal`/`InputMediaDocumentExternal`) with CLI `send-url` and an MCP tool; chunked streaming download to a path is `download-media`; verify `send_url_builds_a_send_media`
- [x] 23.6 **Web apps**: `messages.requestWebView`/`requestSimpleWebView`/`prolongWebView` as ops with CLI `web-view`/`simple-web-view`/`prolong-web-view` and MCP tools; verify `open_web_view_builds_the_method`
- [x] 23.7 **Business setters**: `account.updateBusinessIntro`/`updateBusinessLocation`/`updateBusinessWorkHours`/`updateBusinessGreetingMessage`/`updateBusinessAwayMessage` (set/clear) as ops, CLI (`business-intro`/`business-location`/`business-hours`/`business-greeting`/`business-away`) and MCP tools; verify `update_business_intro_builds_the_method` and `update_business_location_builds_the_method`
- [x] 23.8 **Games & bot web apps**: game send (`send-game`) and `messages.requestAppWebView` (`app-web-view`); `messages.setInlineBotResults` and other bot-API methods stay reachable via `tl.call`; verify `send_game_builds_a_send_media` and `open_app_web_view_builds_the_method`
- [x] 23.9 **Secret chats**: file crypto — `rtd_client::SecretFileKey` (random AES-256 key/IV, md5 fingerprint `md5(key++iv)[0..4] XOR [4..8]`, AES-256-IGE encrypt/decrypt with truncation) with round-trip tests; `messages.sendEncryptedFile` op + MCP tool; sequence numbers/direction were already handled by the message cipher. Full media assembly is composed via these primitives and `tl.call`
- [x] 23.10 **Admin/participants pagination**: `channels.getParticipants` now takes `offset`, and `channels.getAdminLog` takes `max_id`/`min_id` (CLI flags and MCP args); invite-link/joiner paging via `offset_date`/`offset_link`/`offset_user` remains reachable via `tl.call`
- [x] 23.11 **Digests**: `unread-summary` CLI aggregating dialog unread/mention/reaction counts (from `messages.getDialogs`); scheduled jobs on the subscription channel remain out of scope (the runtime already exposes `Handle::subscribe`)
- [x] 23.12 **Remaining families**: the `tl.call` + `tl.methods`/`tl.describe` path reaches every canonical method (payment forms, premium subscriptions, admin filters, …); typed shortcuts stay for the common operations
- [x] 23.13 **Accessibility check**: `discovery_is_enough_to_build_a_call` proves a caller can search, describe and build a `messages.sendMessage` call using only discovery + the bridge, with no Telegram-API prior knowledge

## 24. Wallet and gift sending (M22)

- [x] 24.1 Wallet reads: `wallet.getState` and `wallet.getTransactions` (inbound/outbound) as ops, CLI (`wallet`, `wallet-tx`) and MCP tools; verify `wallet_get_state_builds_the_method` and `wallet_get_transactions_builds_the_method`
- [x] 24.2 Send GRAM/TON: `wallet.sendTransfer` (caller supplies the signed external-message body) as op, CLI (`send-gram`) and MCP tool; verify `wallet_send_transfer_builds_the_method`
- [x] 24.3 Buy+send gifts: `payments.checkCanSendGift`, `payments.sendGift` (getPaymentForm→sendStarsForm with `inputInvoiceStarGift`) and `payments.sendGiftResale` (unique/NFT via `inputInvoiceStarGiftResale`); CLI (`check-gift`, `send-gift`, `send-gift-resale`) and MCP tools; verify `check_can_send_gift_builds_the_method` and `send_star_gift_fetches_the_payment_form`
- [x] 24.4 Events: `updateWalletState`/`updateStarsBalance`/`messageActionGramTransfer` and the rest are already forwarded as `notifications/rtd/update`, so a 3rd-party script owns the receive-GRAM→send-gift policy (this crate is the capability layer only)

## Workflow follow-up

- Sync the delta specs into `openspec/specs/` (new `agent-cli`, `agent-mcp`; updated `secret-chats`) and archive the change after review.
