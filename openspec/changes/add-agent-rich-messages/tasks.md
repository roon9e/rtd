# Tasks

## 1. Client rich builders

- [x] 1.1 Add rich-text builders for math, strike, underline, spoiler, marked, subscript,
  superscript, mention, hashtag, cashtag, bot command, email, phone and anchor; verify unit tests
  assert the produced `RichText` variants
- [x] 1.2 Add block builders for math, table, ordered list, thinking, kicker, pullquote, anchor,
  title and author date (with ordered-list item and table-row/cell helpers); verify unit tests
  assert the produced `PageBlock` variants
- [x] 1.3 `cargo test -p rtd-client` passes

## 2. Operation layer

- [x] 2.1 Add `ops::send_rich(invoker, peer, RichMessage, SendOptions)` that attaches the rich
  message to `messages.sendMessage`; verify a fake records a request whose `rich_message` is set
- [x] 2.2 Add `ops::edit_rich(invoker, peer, id, RichMessage)` (`messages.editMessage`); verify a
  fake records the edit with a rich message and no plain text
- [x] 2.3 Add `split_markdown(source, limit)` on block boundaries with table row-splitting and
  repeated headers; verify a small doc stays one part, a long one splits, and a long table splits by
  rows with the header repeated
- [x] 2.4 Add `ops::send_markdown_file(invoker, peer, path, options, split, limit)` reading the file
  and sending each part; verify it returns one message id per part and rejects a missing path
- [x] 2.5 `cargo test -p rtd-agent` passes

## 3. Surfaces

- [x] 3.1 Add `messages.sendRichMessage`, `messages.editRichMessage` and `media.sendMarkdownFile`
  to the registry and dispatch (the file tool special-cased to return `{parts, message_ids}`);
  verify dispatch builds the right request for inline markdown and rejects an argument set that
  names none or several of `markdown`/`html`/`blocks`
- [x] 3.2 Declare the new tools' arguments in `schema.rs`; verify `tools/list` publishes them (the
  MCP stdio test)
- [x] 3.3 Add `rtd-tg send-rich` (inline `--markdown`/`--html`, or `--markdown-file` with
  `--split`/`--limit`); verify help lists it and `cargo test -p rtd-agent` passes

## 4. Documentation and gate

- [x] 4.1 Document the rich tools in `crates/rtd-agent/README.md`; verify tool names match the
  registry
- [x] 4.2 Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`
  and `cargo test --workspace --locked`; verify green
- [x] 4.3 `openspec validate add-agent-rich-messages --strict` passes

## Workflow follow-up

- Archive the change after review and a green gate.
