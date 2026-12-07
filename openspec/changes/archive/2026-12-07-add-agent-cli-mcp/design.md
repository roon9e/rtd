# Design

## Context

See `proposal.md` - Why. The relevant current state:

- `rtd-client` is a **synchronous** client: `Client<TcpTransport>::invoke(Method) -> Object`, with
  auth, session persistence, pagination, uploader/downloader, updates, middleware, DC resolvers
  and `*_MIGRATE_*` following, calls, and takeout already implemented. `rtd-client::async_client`
  shows the actor-thread pattern that keeps a sync client off the tokio runtime.
- `rtd-fetchtools` is the precedent for a CLI crate built on the library: a shared lib plus
  binaries, with a `client::Tg` bootstrap (env credentials, file session, DC-migrate follow).
- The workspace conventions apply: edition 2024, MSRV tracks stable, `unsafe` forbidden, clippy
  `all = deny`, no `allow(...)`, public items documented, generated crates never hand-edited.

## Goals / Non-Goals

- **Goals**: one shared operation layer reused by both front-ends; correct DC routing and
  long-lived session health; a machine-first output contract; agent-safe tooling.
- **Non-Goals** (design-level): no GUI; no multi-account in one process; no new protocol-core
  work; no server-side changes. Secret-chat and call work reuses existing crypto and signaling.

## Decisions

### One crate, three surfaces

`crates/rtd-agent` holds `ops` (logic) plus two binaries (`rtd-tg`, `rtd-tgmcp`). Each operation is
defined once and rendered twice. Alternative (two crates) rejected: it would duplicate the
operation layer or force a third shared crate.

### Operations are transport-agnostic via an `Invoker`

`ops` depends on a small trait (`Invoker { fn invoke(&mut self, Method) -> Result<Object> }`) and
plain argument/result types, not on the concrete client. The live client implements it; tests use
a fake. This mirrors `rtd-client::pagination::Query`'s driver style and makes operations testable
without a network. Rationale: keeps logic testable and the front-ends thin.

### The runtime is an event-driven actor over a split transport

The runtime owns one connection on a dedicated thread, and it never blocks on a read while waiting
for a reply. After the push milestone the transport is split: a reader thread drains inbound frames
into a channel, and the actor's loop multiplexes over (inbound frame, outbound command, salt timer).
A command writes its request, registers a pending entry keyed by message id, and returns to the
loop; the matching reply frame completes that entry. Each pending entry carries a `oneshot` sender,
so a tool call awaits off the actor.

The decisive property is that **the receive path and the call path are one loop**: a pushed update
never blocks a call, and calls do not block each other (MTProto correlates by `msg_id`, so several
may be in flight). This is concurrency via threads and channels, not Rust `async`: the actor blocks
on a single merged event channel (reader frames plus commands), so no executor or `Future` is
involved. Rejected alternatives: calling the blocking `Client::invoke` on the actor (one slow call
would stall push and every other call - the current `async_client` actor has exactly this
limitation); making the whole library async (touches everything, pulls a runtime into the core, and
buys nothing over threads for this workload).

### Reuse `DcRouter`/resolver, not the minimal `Tg`

The bootstrap builds on `dcs::Resolver`/`DcRouter` and `Client::export_authorization`/
`import_authorization` so login-time and per-operation migrations and file-DC routing are handled
centrally, rather than the fetchtools' single-home-DC shortcut. DC selection is manifest/resolver
driven, not a fixed 1-5 map.

### Push via the existing split-transport primitives

Background receive builds on `transport::Reader` and the `ReadTransport`/`WriteTransport` split
already present: the reader runs on its own thread and the actor's loop treats frames as events.
Long transfers (media, files) run on pooled connections rather than the control actor, so they
never stall control calls. Before the split lands, the runtime is request/response and uses
`updates.getDifference` with a persisted cursor.

### MCP implemented in-crate over stdio JSON-RPC

A minimal server (`initialize`, `tools/list`, `tools/call`, `notifications/*`, `ping`) hand-rolled
on `serde_json`, rather than a framework dependency. Rationale: the surface is small and stable,
and the workspace favors minimal dependencies. Tool schemas are generated from the operation
descriptors so CLI and MCP never drift.

### Machine-first output

JSON is the default; `--human` renders text. Operations return stable records (ids, ISO-8601
dates, resolved names, media kind) rather than raw protocol `Debug`, so agents get stable schemas.

### A generated named-fields JSON bridge for the whole API

The typed operations cover the common paths, but "call anything" needs a generic path that still
avoids TL wire details. The canonical value model (`rtd-tg`) knows constructor ids and field order
but exposes no field metadata, so a named-fields codec cannot be derived at runtime from it alone.
A table-driven bridge is generated instead: `rtd-codegen` emits `crates/rtd-json/src/schema.json`
(every constructor and method with its wire id, result class and ordered fields, including flags
words and presence conditions), and a small hand-written interpreter in `rtd-json` reads that table
to encode named JSON to bytes and decode bytes back. It is a data table plus one interpreter, not a
per-method function per constructor, so the generated footprint stays small and there is a single
code path to verify.

The interpreter's public surface is deliberately narrow: `decode_method`/`encode_method` and
`decode_object`/`encode_object`. Nested class-typed values recurse through the same `{"@type": ...}`
form; vectors are JSON arrays, `string` a JSON string, `bytes` base64, and `int128`/`int256` hex.
This reuses the existing `rtd_tg::Method`/`Object` codecs for validation (the bridge never trusts
its own byte layout), is additive (a new crate; `rtd-client`/`rtd-tg` unchanged), and is checked by
`rtd-codegen verify` for freshness. `rtd-agent` exposes it once as `tl.call`, alongside the typed
operations; the older base64 `tl.invoke` remains as a lower-level fallback. Rejected alternative:
hand-writing per-method bindings, which is thousands of functions and drifts from the schema.

### Secret chats and calls reuse existing layers

Secret-chat crypto is drawn from `rtd-crypto` (AES-IGE, DH) and the generated encrypted model;
calls reuse `rtd-client::calls` signaling and `media` WebRTC. The agent layer adds only the
operation surface and key/fingerprint bookkeeping.

## Risks / Trade-offs

- [Blocking reads mean pull-only until push lands] -> Milestone M3 wires the split transport;
  earlier milestones use `updates.getDifference` with a persisted cursor.
- [`recv_frame` corruption under socket read timeouts] -> Do not add a read timeout; use the
  dedicated reader thread and the existing framing, per `client-background-receive`.
- [Secret-chat file encryption adds crypto surface] -> Keep it in `rtd-client`/`rtd-crypto` with
  test vectors, not in the agent crate.
- [A slow or hung call could block the receive path] -> The actor is event-driven with a pending
  map, so no call blocks the loop; bounded call deadlines and the reader thread keep other requests
  servable, and long polls are avoided in tools.
- [A stalled control write (TCP backpressure) could pause the actor] -> Control frames are tiny and
  written with a timeout; large payloads use pooled connections; a stalled write is treated as a
  connection error and reconnected.
- [Rate limits / flood wait on a real account] -> Reuse `middleware::{FloodWait, RateLimit}` and
  surface `retry_after` in structured results.

## Migration Plan

Additive: a new crate and additive `rtd-client`/`rtd-crypto` APIs; no existing behavior changes.
Land per milestone; each milestone is independently shippable. Rollback is removing the new crate;
library additions are additive and unreferenced by existing code.

## Open Questions

- Whether real-time push (M3) should also expose a blocking "wait for message" tool with a
  server-side timeout, or only notifications plus a cursor. Deferrable; does not change specs.
