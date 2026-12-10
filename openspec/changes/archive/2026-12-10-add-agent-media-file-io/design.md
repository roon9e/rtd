# Design

## Context

See `proposal.md` - Why. The relevant current state:

- `crates/rtd-agent/src/ops.rs` is the single operation layer. Its `Invoker` trait
  (`ops.rs:3429`) only knows `invoke(Method) -> Object`; the `registry()` is the source of truth
  for both surfaces, and `schema.rs::tool_args` gives each tool its JSON-schema arguments.
- `crates/rtd-agent/src/dispatch.rs` maps MCP tool names to ops; the CLI (`bin/rtd-tg.rs`) maps
  subcommands to the same ops.
- `Account` (`account.rs`) already does real transfers: `upload_file` (via `rtd_client::Uploader`)
  and `download` (its own `upload.getFile` loop with a chunk ladder and `FILE_MIGRATE` handling
  through `client_for`/`connect_other`, which exports and imports the session authorization to any
  datacenter). The CLI's `send-file`/`download-media` call these directly.
- `rtd-tgmcp` drives a `Runtime` over a single-DC `MuxClient` (`runtime.rs`, `connect_mux_with` in
  `account.rs:681`). That mux provides background-receive updates but has no multi-DC routing, and
  `Driver::invoke` cannot upload or download. Note `connect_mux_with` already builds a full
  `Account` to obtain the session, then drops it (line 688) - the transfer engine we need is
  created and thrown away today.

## Goals / Non-Goals

**Goals:**
- An MCP tool call sends a local file to any peer, and saves a message's document or photo to a
  local path, without the caller naming TL constructors.
- Downloads reach media stored on any datacenter; uploads use the account's connection.
- The CLI and MCP surfaces stay driven by one registry so they cannot drift.

**Non-Goals:**
- Streaming upload from a reader or streaming download straight to disk with progress; both load
  the file into memory (matching today's CLI behavior). A follow-up can stream.
- Album sends, cached-media resend, file-id resolution.
- Making `MuxClient` itself transfer-capable; `rtd-client` is not modified.
- Sandboxing the path argument; the tool trusts the MCP host's filesystem, as the CLI does.

## Decisions

### Decision: reuse `Account` as the transfer engine; keep it alive in the runtime

`Runtime::connect_with` will keep the `Account` that `connect_mux_with` already opens instead of
dropping it, and the runtime's driver becomes a composite that routes control/updates to the
`MuxClient` and transfers to the `Account`.

*Why:* `Account` already implements multi-DC upload/download correctly (authorization export +
import + `FILE_MIGRATE`), so no transfer logic is re-implemented and `rtd-client` needs no change.

*Alternatives considered:*
- **Generalize `Uploader`/`Downloader` over an invocation trait so `MuxClient` transfers.** This
  would still be single-DC (the mux has one connection and no migrate path), so downloads of media
  on another DC would fail, and it would touch `rtd-client` broadly. Rejected.
- **Open a second `Account` in the MCP binary.** Duplicates connection/session ownership and
  bypasses the `Handle`; keeping the setup `Account` is strictly cheaper. Rejected.

### Decision: extend `Driver` with transfer methods, defaulting to unsupported

`Driver` gains `upload_file(&mut self, name, data) -> Result<InputFile>` and
`download(&mut self, location, size, dc) -> Result<Vec<u8>>`, both defaulting to an
"unsupported" error so test fakes that only implement `invoke` keep compiling. The composite
driver implements them by delegating to `Account`.

*Why:* keeps the runtime's one-thread ownership model - the transfer runs on the same thread that
owns the connection, with no new locking - while leaving `Runtime::spawn(fake)` usable in tests.

### Decision: `Handle` and `ops::Invoker` gain transfer methods

`ops::Invoker` gains the same two methods (default: unsupported) so ops can move bytes. `Handle`
implements them by sending new `Command::Upload`/`Command::Download` variants and awaiting a reply,
exactly like `Command::Invoke`. `Account` implements them by delegating to its existing methods.
`Client` in `bin/rtd-tgmcp.rs` needs nothing new: it wraps `Handle`.

### Decision: two new registry ops, `media.sendFile` and `media.download`

- `media.sendFile(peer, path, caption?, silent?)` - `OpKind::Write`. The op reads the local file,
  uploads it, and sends `messages.sendMedia` with document media and a filename attribute.
- `media.download(id, path)` - `OpKind::Read`. The op fetches the message by id
  (`messages.getMessages`), extracts its media location, downloads it, and writes `path`.

Naming follows the existing non-TL registry entries (`messages.records`, `tl.call`). Dispatch
gains arms for both; `dispatch.rs` reads/writes the local file (the MCP process is the host), and
`tool_args` declares the schemas (`path` as `Arg::Str`, etc.). The CLI's `send-file`/
`download-media` are reimplemented to call these same ops.

### Decision: extract photo locations too

`media.rs` generalizes `document_location` into a `media_location` that returns a location for
document media or the largest `PhotoSize` of photo media, with size and DC, so "download this
photo" works. Document behavior is unchanged.

## Risks / Trade-offs

- **[A long transfer blocks the runtime actor]** → Tool calls queue behind it, but notifications
  still flow because the mux reader thread is separate from the actor. This matches the current
  serial MCP request loop; moving transfers to a worker connection is a follow-up, not a
  regression.
- **[Two live sessions on one auth key]** (mux + the account's home connection) → This is the
  same pattern the client pool already uses; the account connection carries no update handler, so
  updates are delivered once (by the mux). The account connection already exists at startup.
- **[Whole-file transfers in memory]** → Matches today's CLI; bounded by Telegram's document
  limits. Streaming is deferred.
- **[`media.download` writes to an arbitrary path]** → Same trust model as the CLI's
  `download-media`; the path is on the MCP host. Documented, not sandboxed.
- **[Photo extraction coverage]** → Only the largest photo size is chosen; other media kinds
  (audio/video files are documents, so covered) remain as documents. Explicit non-goal above.
