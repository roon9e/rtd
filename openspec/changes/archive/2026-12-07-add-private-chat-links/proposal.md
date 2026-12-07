# Proposal

## Why

Private chats and channels have no public username, so the `t.me/c/<channel_id>/<post_id>` web
form (and its `tg://privatepost?channel=…&post=…` equivalent) cannot be resolved by the existing
username-based deep-link and peer paths — `rtd_client::deeplink::parse` deliberately rejects `c/`
paths, and `contacts.resolveUsername` has no name to resolve. Scripts and AI agents routinely
receive these links and currently cannot act on them. Making them work requires deriving the
channel's access hash from the account's own data rather than from the URL.

## What Changes

- **Deep-link parsing (additive)**: extend `rtd_client::deeplink` to recognise the private-post
  forms and return a typed referral carrying the raw channel id and optional post id, without
  changing the existing `Resolve`/`Join` behaviour or the public `Deeplink` enum.
- **Peer resolution by id**: add a client helper that resolves a private channel id to an
  `InputPeerChannel` from the entity cache, populating the cache from the account's dialogs
  (`messages.getDialogs`) when the channel is not cached yet.
- **Agent peer addressing**: accept a private-post link (`t.me/c/…`, `tg://privatepost?…`) anywhere
  an agent peer target is accepted, so existing read/send ops act on that chat.
- **Linked-message fetch**: add an operation, a CLI command and (via the existing operation-to-tool
  mapping) an MCP tool that resolves a private-post link and fetches the referenced post, returning
  a curated record.
- Out of scope: chats the account is not a member of and has no dialog for (no access hash is
  obtainable), and public username/invite resolution (unchanged).

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `client-media-helpers`: deep-link parsing additionally recognises private-post links and yields a
  typed referral with the channel and post identifiers.
- `client-peers`: peer resolution additionally resolves a private channel by its numeric id, using
  the cached entity or the account's dialogs to obtain the access hash.
- `agent-cli`: peer addressing additionally accepts private-post links, and a new command fetches
  the message a private-post link points at.

## Impact

- **Crates**: `rtd-client` (`deeplink.rs` additive parse helper; `peers.rs` resolve-by-id helper);
  `rtd-agent` (`ops.rs` new op, `dispatch.rs` peer-target resolution, `bin/rtd-tg.rs` command,
  `bin/rtd-tgmcp.rs` tool exposure is automatic).
- **Dependencies**: none new.
- **Wire/codegen**: no TL or generated-code change; uses existing `messages.getDialogs` /
  `channels.getMessages`.
- **Docs**: `crates/rtd-agent/README.md` and `CHANGELOG.md` note the new target form and command.
