# Tasks

## 1. Client deep-link parsing (client-media-helpers)

- [x] 1.1 Add a public `PrivatePost { channel_id: i64, post_id: Option<i32> }` and `parse_private_post(&str) -> Option<PrivatePost>` to `crates/rtd-client/src/deeplink.rs`, handling `t.me/c/<id>[/<post>]`, `telegram.me`/`telegram.dog` hosts, and `tg://privatepost?channel=..&post=..`; verify `cargo test -p rtd-client deeplink` covers both forms, the channel-only form, and non-private links returning `None`
- [x] 1.2 Confirm the existing `Deeplink`/`parse` API is unchanged (still rejects `c/`), and verify `cargo test -p rtd-client deeplink` still passes the existing resolve/join scenarios

## 2. Client peer resolution by id (client-peers)

- [x] 2.1 Add `PeerManager::resolve_private_channel(&self, client, channel_id)` in `crates/rtd-client/src/peers.rs` that returns the cached `ResolvedPeer::Channel` when present and otherwise pages `messages.getDialogs` (bounded) while caching seen entities; verify a unit test returns the cached channel without a dialog fetch and another finds the channel from a dialogs response
- [x] 2.2 Verify the miss case returns an error (no invented access hash) with a unit test, and document the method and its bounded-scan limitation in its doc comment

## 3. Agent private-channel resolution and peer addressing (agent-cli)

- [x] 3.1 Add `ops::resolve_private_channel(invoker, channel_id) -> Result<InputPeer>` in `crates/rtd-agent/src/ops.rs`, paging `messages.getDialogs` with a page budget and matching `Chat::Channel`; verify a unit test resolves a channel from a fake dialogs response and errors when absent
- [x] 3.2 Detect private-post links in `crates/rtd-agent/src/dispatch.rs` `peer`/`peer_target` and route them to `ops::resolve_private_channel`; verify a dispatch unit test resolves a `t.me/c/..` target to an `InputPeerChannel`
- [x] 3.3 Detect private-post links in `crates/rtd-agent/src/bin/rtd-tg.rs` `input_peer`/`username_of` and route them to the resolver; verify `rtd-tg resolve <t.me/c/.. link>` resolves to the channel against the live account
- [x] 3.4 Document the accepted private-post target form in `crates/rtd-agent/README.md` and verify the described example matches the implemented argument handling

## 4. Linked-message fetch (agent-cli / agent-mcp)

- [x] 4.1 Add `ops::message_from_link(invoker, private_post)` in `crates/rtd-agent/src/ops.rs` using `channels.getMessages` with `InputMessage::InputMessageID` and rendering via `rtd_agent::records::message_records`; verify a unit test returns the fetched post as a curated record
- [x] 4.2 Add the operation to the `OpSpec` registry and dispatch it in `crates/rtd-agent/src/dispatch.rs` (parsing the link, rejecting a link without a post id); verify a dispatch unit test returns a record and that a postless link is rejected
- [x] 4.3 Add the `message-link` command to `crates/rtd-agent/src/bin/rtd-tg.rs` (usage, dispatch arm, help text); verify `rtd-tg message-link <t.me/c/.. link>` fetches the post against the live account
- [x] 4.4 Confirm the new operation surfaces as an MCP tool via the existing operation-to-tool mapping; verify the tool appears in the server's tool list
- [x] 4.5 Document the new command and tool in `crates/rtd-agent/README.md` and note the addition in `crates/rtd-agent/CHANGELOG.md`, and verify the documented invocation matches the implementation

## 5. Integration verification

- [x] 5.1 Run the full gate (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo run --locked -p rtd-codegen -- verify`) and verify all pass
- [x] 5.2 End-to-end against the live account: resolve and fetch the message referenced by a real `t.me/c/<channel_id>/<post_id>` link for a channel the account is in, and verify the returned record matches the post

## Workflow follow-up

- After review, sync the delta specs (`openspec sync` or archive) and archive this change.
