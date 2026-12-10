# Tasks

## 1. Operation-layer transfer capability

- [x] 1.1 Add `upload_file(&mut self, name, data) -> Result<InputFile>` and
  `download(&mut self, location, size, dc) -> Result<Vec<u8>>` to `ops::Invoker`, defaulting to an
  "unsupported" error; verify it compiles and an `Invoker` that only implements `invoke` still
  works in the existing fake-based tests
- [x] 1.2 Implement the two methods for `Account`, delegating to its existing `upload_file`/
  `download`; verify `cargo test -p rtd-agent` still passes
- [x] 1.3 Add ops `send_file(invoker, peer, path, caption, silent)` and
  `download_media(invoker, msg_id, peer?, path)` that read/upload/send and fetch/write; verify
  unit tests assert `send_file` builds a `messages.sendMedia` with document media and that a
  missing path and a media-less message each return an error

## 2. Runtime transfer path

- [x] 2.1 Extend the `runtime::Driver` trait with `upload_file`/`download` defaulting to
  unsupported; verify existing fake drivers in tests still compile and pass
- [x] 2.2 Stop dropping the `Account` in `connect_mux_with`; hand it to the runtime and route
  transfers to it while control/updates stay on the `MuxClient` (composite driver); verify a unit
  test drives a fake driver's `upload_file`/`download` through the runtime thread
- [x] 2.3 Add `Command::Upload`/`Command::Download` and implement `Handle::upload_file`/
  `Handle::download`; verify a round-trip test receives the driver's reply through the handle

## 3. Media extraction and dispatch

- [x] 3.1 Generalize `media::document_location` into `media::media_location`, returning the
  largest photo size for `messageMediaPhoto` and the document location otherwise; verify a
  photo-media test yields a location with the size and datacenter of the largest size
- [x] 3.2 Add `media.sendFile`/`media.download` to `schema.rs::tool_args` and dispatch arms that
  resolve the peer, read/write the local file, and call the ops; verify unit tests cover the
  schema (required `peer`/`path`) and an invalid-argument rejection

## 4. CLI parity

- [x] 4.1 Reimplement `rtd-tg send-file` and `download-media` on the shared ops so both surfaces
  use one code path; verify `cargo test -p rtd-agent` passes and the CLI help still lists both
  commands

## 5. Integration and documentation

- [x] 5.1 Document the file tools and their path arguments in `crates/rtd-agent/README.md`;
  verify the documented MCP tool names match the registry and the CLI examples run as written
- [x] 5.2 Run the full gate in WSL (`cargo fmt --all --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace --locked`); verify it is green and the
  MCP stdio test still round-trips `tools/list` including the new tools

## Workflow follow-up

- Archive the change after review and a green gate.
