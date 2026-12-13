# Proposal

## Why

Telegram rich messages (layer 233+) carry headings, lists, tables, links and LaTeX formulas as a
tree of `PageBlock`/`RichText` values, and the server also accepts raw rich HTML/Markdown for it to
parse. `rtd-client` can attach a rich message to a send or edit, but the agent surfaces never
expose that power: `ops` always sets `rich_message: None`, `rtd-tg send` writes plain text, and the
MCP server has no rich tool. The only way to send a formula, a table or any rich text today is the
`tl.call` escape hatch with hand-built named JSON.

That gap has a concrete failure: a document written as Markdown and pasted into the Telegram app
loses its `$...$` formulas, because the app's paste path does not run the math rule, while the
server's `inputRichMessageMarkdown` parser does. Feeding the same Markdown through the rich-message
pipeline renders the formulas. Preparing a future search/answering bot needs this natively.

## What Changes

- **Complete `rtd-client::rich` coverage**: builders for the math nodes (`textMath`,
  `pageBlockMath`), the remaining text nodes (strike, underline, spoiler, marked, subscript,
  superscript, mention, hashtag, cashtag, bot command, email, phone, anchor) and the remaining
  chat-oriented blocks (table, ordered list, thinking, kicker, pullquote, anchor, title, author
  date), so a structured formula/table message needs no raw TL.
- **Rich sends in the operation layer**: `ops::send_rich`, `ops::edit_rich`, and a Markdown-file
  adapter `ops::send_markdown_file` that reads a local `.md` file, splits it on block boundaries so
  no part trips Telegram's rich-message size cap, and sends each part as an
  `inputRichMessageMarkdown`.
- **Native agent tools**: registry ops `messages.sendRichMessage`,
  `messages.editRichMessage` (inline `markdown` / `html` / `blocks`) and `media.sendMarkdownFile`
  (a local `.md` path, optional splitting), each with an MCP `inputSchema`.
- **CLI parity**: a `rtd-tg send-rich` command that sends inline Markdown/HTML or a Markdown file
  through the same ops.
- **Docs**: the `rtd-agent` README documents the rich tools.

Not **BREAKING**: additive registry entries, ops and builders; existing commands and output are
unchanged.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `client-rich-messages`: the builder covers math nodes, the full chat text-node set and the
  table/ordered-list/thinking blocks.
- `agent-mcp`: expose rich-message send/edit and a Markdown-file adapter as native tools.
- `agent-cli`: the sending requirement names rich Markdown/HTML and Markdown-file sends.

## Impact

- `crates/rtd-client`: `rich.rs` (new builders + tests). No wire-format change; the generated
  `rtd-tg` constructors already exist.
- `crates/rtd-agent`: `ops.rs` (three new ops + message splitting + registry), `dispatch.rs`
  (arms and a structured multi-part result), `schema.rs` (argument schemas), `bin/rtd-tg.rs`
  (`send-rich`), README.
- No new dependencies. Generated code is untouched.
