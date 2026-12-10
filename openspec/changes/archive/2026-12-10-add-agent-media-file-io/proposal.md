# Proposal

## Why

An agent driving `rtd-tgmcp` cannot send or fetch a file: the shared operation registry
(`crates/rtd-agent/src/ops.rs`) exposes only single-call TL methods, while the CLI's
`send-file`/`download-media` commands were built directly on `Account::upload_file`/`Account::download`
and never became ops. Because an upload is a multi-step `upload.saveFilePart`/`saveBigFilePart`
sequence and a download is a streamed, media-DC-routed `upload.getFile` loop, neither fits the
`Invoker::invoke(Method)` dispatch the MCP server relies on — so `tl.call` cannot express them
either (an `InputFile` needs pre-uploaded parts). The result is that a routine "send this file" or
"save that attachment" has no native agent path, forcing an agent into raw TL or an external file
host. The fix makes file I/O a first-class agent operation on both surfaces.

## What Changes

- **Transfer capability on the operation layer**: `ops::Invoker` gains `upload_file` and
  `download` (defaulting to an unsupported error), implemented by `Account` and by the runtime
  `Handle`, so an operation can move bytes without knowing the connection details.
- **A multi-DC transfer engine in the runtime**: `rtd-tgmcp` currently drives a single-DC
  `MuxClient`, which cannot reach media on another datacenter. The runtime gains a transfer path
  backed by the account connection it already opens during setup, so uploads run on the home DC
  and downloads follow the media's DC through the existing export/import authorization path. The
  control/update path stays on the multiplexed client.
- **Native agent tools**: new registry ops `media.sendFile` (peer, local `path`, optional
  `caption`, `silent`) and `media.download` (message `id`, destination `path`, optional `peer`)
  with MCP `inputSchema`s, so an agent sends and saves files by path with no out-of-band hosting.
- **Broader media extraction**: the download helper understands photo media in addition to
  documents, so "download this photo" works.
- **CLI parity**: `rtd-tg send-file` and `rtd-tg download-media` are reimplemented on the shared
  ops so the two surfaces cannot drift.
- **Docs**: the `rtd-agent` README documents the file tools and their path arguments.

Not **BREAKING**: additive registry entries and ops; existing CLI command names and output stay
compatible. `rtd-client` is unchanged.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `agent-mcp`: expose native file send/download tools backed by the operation layer, with
  schemas, safety annotations, structured results and media-DC routing.
- `agent-cli`: the media requirement names path-based `send-file`/`download-media`, including
  sending a local file as a document and downloading a message's document or photo to a path.

## Impact

- `crates/rtd-agent`: `ops.rs` (trait + registry), `dispatch.rs`, `schema.rs`, `account.rs`
  (delegate to the shared ops), `media.rs` (photo locations), `runtime.rs` (transfer-capable
  driver + commands), `bin/rtd-tg.rs` (reuse ops), `bin/rtd-tgmcp.rs` (invoker transfer methods),
  README.
- `crates/rtd-client`: no source changes (its uploader/downloader and `Account` transfer helpers
  are reused as-is).
- No new dependencies. Generated code (`crates/rtd-tg/src/lib.rs`) is untouched.
