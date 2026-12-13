# Design

## Context

See `proposal.md` - Why. The relevant current state:

- `crates/rtd-client/src/rich.rs` defines `RichMessage` (`Html`/`Markdown`/`Blocks`) and a partial
  set of builders; `message.rs` already plumbs `rich_message` through `RequestBuilder` and
  `edit_rich_message`.
- `crates/rtd-agent/src/ops.rs` is the single operation layer; `registry()` is the source of truth
  for the CLI and MCP, and `schema.rs::tool_args` gives each tool its JSON-schema arguments.
  `ops::send_text` builds a `RequestBuilder` but never attaches a rich message.
- `dispatch.rs` maps tool names to ops; the CLI maps subcommands to the same ops.
- Telegram's Rich Message Markdown parser turns `$...$` into `textMath` and `$$...$$` (display) into
  `pageBlockMath`; `\(...\)` is not recognised. It also silently drops a table once a rich message
  grows past roughly 8–10 KB, so one message cannot carry an arbitrarily long Markdown document.

## Goals / Non-Goals

**Goals:**
- Send and edit a rich message from named JSON with no `tl.call`: inline Markdown, inline HTML, or
  a structured block tree.
- Send a local Markdown file as rich text, splitting it so every part renders (formulas included).
- One registry drives both surfaces.

**Non-Goals:**
- A local Markdown→blocks parser; parsing stays server-side (`inputRichMessageMarkdown`).
- Reconstructing Telegram's exact split-point or emulating its truncation; we split on our own
  block boundaries well under the cap.
- Interactive button `TextButton`/`PageBlockButtonRow` authoring helpers beyond the wire types
  already reachable through `blocks`.
- Streaming a file; the `.md` file is read into memory, as `media.sendFile` does.

## Decisions

### Decision: inline rich args (`markdown`/`html`/`blocks`) rather than a parse-mode flag

`messages.sendRichMessage` and `messages.editRichMessage` take exactly one of `markdown`, `html`
or `blocks` and map it to `RichMessage::markdown`/`html`/`blocks`. Inline text is the common case
(an answering bot renders an LLM reply); `blocks` accepts the named-JSON `PageBlock` array for the
rare structured case, decoded per item with `rtd_json::decode_object`.

*Why:* matches the three wire variants exactly and keeps each tool's schema self-describing.
Rejected a `format` discriminator because it duplicates the field name and invites mismatches.

### Decision: a dedicated `media.sendMarkdownFile` adapter that splits on block boundaries

The adapter reads a `.md` file, splits it into blocks on blank lines, greedily packs blocks into
chunks under a size `limit` (default ~8 KB) and sends one `inputRichMessageMarkdown` per chunk. A
Markdown table is one block, so it is never split across messages; a table longer than the limit is
split by rows with its header row repeated on each continuation so it still renders. Returns
`{ "parts": N, "message_ids": [...] }`.

*Why:* the size cap is a real Telegram behaviour (a single 100-row table was dropped entirely). A
file adapter that ignores it silently loses content. Splitting on block boundaries never breaks a
formula, which cannot span blank lines.

*Alternatives considered:*
- **Send the whole file in one message.** Silently truncates past the cap. Rejected.
- **Split on raw byte offsets.** Can cut a formula or a table mid-row. Rejected.

### Decision: one `RichSend` result, rendered as a JSON object by dispatch

`ops::send_markdown_file` returns the parts it sent; `dispatch` special-cases it (like
`messages.records`) and returns `{ "parts", "message_ids" }`, extracting ids from each `Updates`
result. `messages.sendRichMessage`/`editRichMessage` return the raw `Updates` object like every
other mutating op.

*Why:* a multi-message send has no single `Object` to return; a small structured summary is the
most useful result for an agent.

### Decision: extend `rtd-client::rich` rather than the agent

Formulas and tables are wire constructs; the builders belong next to `RichMessage` so the CLI, MCP
and any future bot share them. The agent only ranges over `RichMessage`.

## Risks / Trade-offs

- **[Splitting changes message count]** → A long document becomes several messages; the summary
  reports the count. Callers wanting one message pass `split: false`.
- **[A single block larger than the limit]** → Sent as one message and may be truncated by the
  server; documented. Only pathological blocks hit this after table row-splitting.
- **[Block-JSON trust]** → `blocks` is decoded with the embedded schema and rejected if it names an
  unknown constructor; no wire bytes are accepted.
