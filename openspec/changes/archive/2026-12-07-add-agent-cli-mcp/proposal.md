# Proposal

## Why

`rtd-client` is a complete MTProto 2.0 client library, but there is no first-class way for a
person or an AI agent to drive a Telegram account non-interactively. The mature userbot
libraries (Telethon, Pyrogram) expose broad account functionality but are Python, GUI-adjacent
and not agent-native, and nothing in this tree offers a scriptable command surface plus an MCP
server. This change adds a **non-GUI Telegram client**: a CLI and an MCP server over one shared
operation layer, so scripts and AI agents can act on an account's behalf.

## What Changes

- New crate `crates/rtd-agent`: a shared operation layer (`ops`) plus two binaries,
  `rtd-tg` (CLI) and `rtd-tgmcp` (MCP server).
- **Account bootstrap**: credentials from env/config, file-backed session, all four login flows
  (phone code + 2FA, bot token, imported session, QR), and client DC routing (endpoint
  discovery, login-time `PHONE_MIGRATE`, authorization export/import, data-driven DC labels).
- **Operation coverage** (each op exposed as both a CLI subcommand and an MCP tool): read
  (dialogs, history incl. forum topics, search, drafts, pinned, unread), messaging (send with
  topic/reply/schedule/repeat/silent/effects, edit, delete, forward, reactions, polls), media
  I/O (upload/download/stream, thumbnails, file-ids), chats and admin, contacts and profile,
  forums/topics management, stories, bots/inline, business, digests, gifts and NFT gifts,
  secret chats and calls.
- **Universal named-JSON access**: a new generated-data crate `crates/rtd-json` converts between
  plain named JSON and the canonical value model (method decode/encode and object decode/encode,
  recursively, with no TL wire details), exposed as the `tl.call` op, the `rtd-tg call` command and
  an MCP tool, so an agent can reach every API method without per-method bindings.
- **Push and session health**: wire the client's background-receive path so updates/subscriptions
  are delivered without a pending call, plus multi-salt refresh.
- Library reach-ins where behavior is not yet exposed: background-receive wiring, `FILE_MIGRATE`
  media routing helpers, a client secret-chat layer, and call-operation wiring.
- Single account per process (multi-account is out of scope).

## Capabilities

### New Capabilities

- `agent-cli`: the non-GUI command surface that acts on a Telegram account (auth, read, write,
  media, admin, secret chats, calls, digests), with structured JSON output by default.
- `agent-mcp`: the Model Context Protocol server that exposes the operation layer as tools over
  stdio, with read-only/destructive annotations and push notifications.

### Modified Capabilities

- `secret-chats`: add a client end-to-end encrypted-chat layer (key agreement, encrypted text
  and media send/receive, service messages), beyond the existing generated value model.

## Impact

- **Crates**: new `rtd-agent`; new `rtd-json` (a hand-written interpreter over a generated
  `schema.json` field table); `rtd-client` (background-receive wiring, DC-routing helpers,
  `FILE_MIGRATE` media routing, client secret-chat layer, call wiring); `rtd-crypto`
  (secret-chat key and file crypto if not already present).
- **Dependencies**: `serde`/`serde_json` and `tokio` for `rtd-agent` only.
- **Out of scope**: the multi-datacenter **server** runtime (`multi-dc`, frozen); multi-account
  sessions; GUI.
