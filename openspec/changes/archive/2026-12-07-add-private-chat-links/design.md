# Design

## Context

See `proposal.md` — Why.

Current state that shapes the approach:

- `rtd_client::deeplink::parse` returns a public `Deeplink` enum (`Resolve`/`Join`) and
  deliberately rejects `c/` paths (`crates/rtd-client/src/deeplink.rs`). It is a published type, so
  adding a variant is a source-breaking change for downstream exhaustive matches.
- `rtd_client::peers::PeerManager` already caches entities by `(PeerKind, id)`
  (`get_by_id`, `cache_entities`) and resolves usernames by calling `Client::invoke` directly.
- `rtd-agent`'s operations are generic over its own `Invoker` trait and do **not** hold a
  `PeerManager`; `rtd-agent` already reimplements username resolution as `ops::resolve_username`
  over `Invoker` (parallel to `PeerManager::resolve`).
- Channel message ids are per-channel, so a bare id cannot be fetched with `messages.getMessages`;
  the channel must be supplied via `channels.getMessages`.

## Goals / Non-Goals

- **Goals**: recognise private-post links additively; resolve a channel id to a usable
  `InputPeerChannel` from the account's own data; make every existing peer target accept the link;
  fetch the linked post as a curated record.
- **Non-Goals** (design-level): resolving channels the account has no access to; persisting the
  entity cache across processes; changing public username/invite resolution; a UI.

## Decisions

### D1 — Additive parse helper, not a new `Deeplink` variant
Add a public `PrivatePost { channel_id: i64, post_id: Option<i32> }` and
`parse_private_post(&str) -> Option<PrivatePost>` in `rtd-client`'s deeplink module, and leave the
`Deeplink` enum and `parse` untouched.
- *Why*: keeps `rtd-client` source-compatible for other consumers (the stated constraint). A new
  enum variant would break any downstream `match`.
- *Alternative rejected*: extend `Deeplink` with a `PrivatePost` variant — cleaner API, but
  breaking.

### D2 — Obtain the access hash from the cache, else the account's dialogs
Resolution first consults the cached entity (`get_by_id(Channel, id)`), and on a miss pages
`messages.getDialogs`, caching every entity seen, until the channel id is found; if it is never
found, resolution fails.
- *Why*: the access hash is account-bound and is not derivable from the link; dialogs are the only
  id → access-hash path available without already holding the hash.
- *Alternatives rejected*: require callers to pass `access_hash` (unfriendly); `channels.getChannels`
  or `messages.getPeerDialogs` (both require the very hash we are trying to find).
- *Bounded scan*: the dialog walk is capped (a page/limit budget) so a missing channel fails fast
  instead of paging the entire account.

### D3 — Two resolve entry points, mirroring `resolve_username`
- `rtd-client`: add `PeerManager::resolve_private_channel(&self, client, channel_id)` returning a
  cached `ResolvedPeer` or populating it from dialogs (client-peers spec).
- `rtd-agent`: add `ops::resolve_private_channel(invoker, channel_id)` over the `Invoker` trait.
- *Why*: this exactly mirrors the existing `PeerManager::resolve` / `ops::resolve_username` pair;
  the agent's ops cannot reach a `PeerManager`, and coupling the library API to the agent's trait
  would invert the dependency.

### D4 — Fetch the linked post with `channels.getMessages`
Build `InputChannel { channel_id, access_hash }` and call `channels.getMessages` with
`InputMessage::InputMessageID { id: post_id }`.
- *Why*: channel message ids are per-channel; `messages.getMessages` cannot identify the channel
  from the id alone.
- The returned message is rendered through the existing `rtd_agent::records::message_records`
  curated form for a consistent record shape.

### D5 — Route the link through the shared peer-target helpers
Detect private-post links inside the existing target functions (`dispatch::peer`/`peer_target`,
`rtd-tg::input_peer`) so **every** op that takes a peer accepts the link, not just the new command.
- *Why*: matches the "peer addressing" contract; avoids a parallel code path per op.

### D6 — MCP exposure is automatic
Add the new operation to the `OpSpec` registry; the MCP server's operation-to-tool mapping and the
CLI's command table expose it without bespoke wiring.

## Risks / Trade-offs

- [Channel not in the dialog scan] → bounded scan fails with a clear error; the cache is also
  refreshed from updates, so a recently-seen channel resolves without a fetch.
- [Stale cached access hash] → on an `ACCESS_HASH`/`CHANNEL_INVALID` style failure the caller can
  re-run; the resolver re-reads dialogs on a cache miss. Keeping the cache transient avoids
  persisting bad hashes.
- [Dialog paging cost/flood] → cap the page budget; the scan is read-only and low-rate.
- [`/c/<id>` could name a legacy chat] → `/c/` forms address channels/supergroups; the resolver
  returns `InputPeerChannel` only and errors otherwise.

## Migration Plan

Purely additive; no deployment or data migration. Rollback is a revert of the branch (no persisted
state is introduced).

## Open Questions

None that would change the specs or the approach.
