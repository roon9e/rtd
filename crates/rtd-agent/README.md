# rtd-agent

A non-GUI Telegram client for scripts and AI agents, built on the [`rtd-client`](../rtd-client)
library. It ships two surfaces over one shared operation layer:

- **`rtd-tg`** — a command-line client that prints machine-readable JSON by default (`--human`
  pretty-prints it).
- **`rtd-tgmcp`** — a Model Context Protocol server over stdio that exposes the same operations as
  tools to AI agents.

The design and milestone plan live in
[`openspec/changes/add-agent-cli-mcp`](../../openspec/changes/add-agent-cli-mcp).

## Build

```console
cargo build -p rtd-agent
```

## CLI

`rtd-tg help` lists everything. Command groups:

- **Auth** — `login sendcode|code|bot|qr`, `login import-telethon`/`import-tdata`, `me`, `logout`,
  `sessions [revoke]`, `privacy get`, `password`/`password-settings`/`set-password`/`remove-password`.
- **Read** — `resolve`, `dialogs`, `history`, `records`, `message-link`, `topics`, `search`, `search-global`,
  `mentions`, `unread-summary`.
- **Write** — `send`, `send-rich`, `dice`, `edit`, `delete`, `forward`, `react`, `read`, `typing`,
  `draft`, `pin`/`unpin`, `send-file`, `download-media`, `scheduled`/`scheduled-ids`,
  `send-scheduled`/`delete-scheduled`, `send-poll`, `send-geo`, `send-venue`, `send-contact`,
  `send-url`.
- **Chats** — `join`, `leave`, `create-group`, `create-channel`, `participants`, `admin-log`,
  `kick`/`unban`, `promote`, `slow-mode`, `forum`, `delete-history`, `archive`/`unarchive`,
  `create-invite`/`invites`/`invite`/`edit-invite`/`revoke-invite`, `join-invite`/`check-invite`,
  `invite-importers`, `join-request`/`join-requests-hide`.
- **Contacts** — `contacts`, `search-contacts`, `add-contact`, `delete-contact`, `block`/`unblock`,
  `common-chats`, `set-profile`, `set-username`, `full-user`, `set-profile-photo`/`set-channel-photo`/`set-chat-photo`.
- **Notifications / stats** — `notify`, `mute`/`unmute`, `stats`, `mg-stats`.
- **Topics** — `create-topic`, `rename-topic`, `close-topic`/`reopen-topic`, `pin-topic`.
- **Account/misc** — `app-config`, `nearest-dc`, `cdn-config`, `pinned-dialogs`, `chat-about`,
  `full-channel`, `full-chat`, `edit-data`, `user-photos`, `peer-dialogs`, `sticker-set`/
  `sticker-set-id`, `all-stickers`, `search-stickers`.
- **Stories** — `stories`, `archive-stories`, `read-stories`, `react-story`, `send-story`.
- **Bots** — `inline-query`, `send-inline`, `callback`, `web-view`/`simple-web-view`/
  `prolong-web-view`, `send-game`, `app-web-view`.
- **Business** — `business-bots`, `quick-replies`, `chat-links`, `resolve-link`, `business-intro`,
  `business-location`, `business-hours`, `business-greeting`, `business-away`.
- **Digests** — `catch-up`, `export`.
- **Calls** — `discard-call`, `group-join`, `group-leave`.
- **Gifts & wallet** — `gifts`, `gift-options`, `saved-gifts`, `unique-gift`, `gift-collections`,
  `save-gift`/`convert-gift`/`upgrade-gift`/`transfer-gift`/`display-gift`/`delete-gift`,
  `check-gift`, `send-gift`, `send-gift-resale`, `wallet`, `wallet-tx`, `send-gram`.
- **Any method** — `call <method> ['<params-json>']` invokes any Telegram API method from named
  JSON through the generated [`rtd-json`](../rtd-json) bridge (nested values carry their own
  `@type`); `methods`/`describe` discover the API offline; `invoke` is the lower-level
  `{"@type","body"}` escape hatch.

## Examples

```console
# Bootstrap
rtd-tg login qr                       # scan the QR (terminal or RTD_AGENT_QR_HTML page)
rtd-tg me

# Read (raw vs curated)
rtd-tg history @somegroup --topic 12 --limit 30
rtd-tg records @somegroup --limit 10  # {id, date_iso, peer, from, text, media, reply, forward}

# Private chats with no username: a t.me/c/<id>/<post> link works as any <peer>…
rtd-tg records https://t.me/c/2941121338/179705 --limit 5
# …and message-link fetches the exact post the link points at.
rtd-tg message-link https://t.me/c/2941121338/179705

# Write
rtd-tg send @alice "hello" --silent
# Rich text: headings, lists, tables and $...$ LaTeX formulas are parsed by the server.
rtd-tg send-rich @alice --markdown "**Energy** is \$E = mc^2\$"
# A local Markdown file is sent as rich text, split so a long document stays renderable.
rtd-tg send-rich me --markdown-file ./report.md
rtd-tg send-file me ./report.pdf
rtd-tg send-file @alice ./photo.png --caption "look" --silent
rtd-tg download-media 12345 ./out.pdf
rtd-tg send-url @alice https://example.com/cat.jpg

# Admin
rtd-tg participants @chan --offset 100 --limit 50
rtd-tg admin-log @chan --max-id 500 --min-id 100

# Gifts and the internal wallet
rtd-tg gifts
rtd-tg check-gift 12345
rtd-tg send-gift @alice 12345 --message "enjoy" --upgrade
rtd-tg wallet
rtd-tg wallet-tx --inbound --limit 20

# Discover and call anything (no TL knowledge)
rtd-tg methods send
rtd-tg describe messages.sendMessage
rtd-tg call messages.sendMessage '{"peer":{"@type":"inputPeerSelf"},"message":"hi","random_id":1}'
```

## MCP server

`rtd-tgmcp` speaks newline-delimited JSON-RPC 2.0 on standard input/output and connects lazily on
the first tool call.

```console
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | rtd-tgmcp
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | rtd-tgmcp
```

Unsolicited updates (`updateWalletState`, `updateStarsBalance`, `messageActionGramTransfer`, new
messages, …) are delivered as `notifications/rtd/update`, so a host script can react to them and
schedule jobs with `rtd_agent::schedule::Due`. This crate is the capability layer only — the
"if GRAM received, then send a gift" policy lives in the script.

File transfer is first-class on both surfaces: `media.sendFile` (`peer`, `path`, optional
`caption`/`silent`) uploads a local file and sends it as a document, and `media.download`
(`id`, `path`) fetches a message's document or photo and writes it to `path` (routing the transfer
to the media's datacenter). The `path` is on the machine running the server, so it must be
readable (send) or writable (download) there.

Rich text is native too. `messages.sendRichMessage` and `messages.editRichMessage` take exactly one
of `markdown`, `html` or `blocks` (a named-JSON `PageBlock` array) and send a Telegram rich message;
the server parses Markdown and HTML, so `$...$` becomes an inline formula (`$$...$$` on its own
lines a display formula) and tables and lists render — no `tl.call` needed. `media.sendMarkdownFile`
(`peer`, `path`, optional `split`/`limit`) reads a local `.md` file and sends it as one or more rich
messages, splitting a long document on block boundaries and returning `{parts, message_ids}`.

```console
# MCP: send a formula-bearing Markdown message
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"messages.sendRichMessage",
  "arguments":{"peer":"me","markdown":"Euler: $e^{i\\pi}+1=0$"}}}' | rtd-tgmcp
# MCP: render a whole .md file (splitting it if long)
echo '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"media.sendMarkdownFile",
  "arguments":{"peer":"me","path":"./report.md"}}}' | rtd-tgmcp
```

## Configuration

| Variable | Effect | Default |
|---|---|---|
| `RTD_AGENT_SESSION` | Session file path | `rtd-agent.session` |
| `RTD_AGENT_DC` | Home datacenter id | `2` |
| `RTD_AGENT_2FA` | 2FA password (login and password management) | none |
| `RTD_AGENT_QR_HTML` | Path for a self-refreshing QR login page | none |
| `SOCKS5_PROXY` / `RTD_AGENT_PROXY` | Route connections through a SOCKS5 proxy (`host:port`, `socks5://`, or `socks5h://`) | none |
| `RTD_AGENT_API_ID` / `RTD_AGENT_API_HASH` | Application credentials | public TDesktop app |
| `TG_API_ID` / `TG_API_HASH` | Fallback credentials | |
| `TELEGRAM_API_ID` / `TELEGRAM_API_HASH` | Fallback credentials | |

> The bundled public TDesktop `api_id` is frequently rejected with
> `API_ID_PUBLISHED_FLOOD` on login. Set your own `RTD_AGENT_API_ID`/`RTD_AGENT_API_HASH`
> (from <https://my.telegram.org>) for real logins.

## Status

Feature-complete against the plan: account bootstrap and every login flow (phone code + 2FA, bot,
QR, imported session/tdata), DC routing, the multiplexed push runtime, the full read/write/media/
admin/contacts/topics/stories/bots/business/digest/call/secret-chat/gift/internal-wallet surface,
curated records, and universal named-JSON access with offline discovery. See
[`tasks.md`](../../openspec/changes/add-agent-cli-mcp/tasks.md).
