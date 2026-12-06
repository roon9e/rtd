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

- **Auth** — `login sendcode|code|bot`, `login qr`, `me`, `logout`, `sessions [revoke]`, `privacy get`.
- **Read** — `resolve`, `dialogs`, `history`, `topics`, `search`, `search-global`, `mentions`,
  `unread-summary`.
- **Write** — `send`, `dice`, `edit`, `delete`, `forward`, `react`, `read`, `typing`, `draft`,
  `pin`/`unpin`, `send-file`, `download-media`, `scheduled`/`scheduled-ids`, `send-scheduled`/
  `delete-scheduled`, `send-poll`, `send-geo`, `send-venue`, `send-contact`.
- **Chats** — `join`, `leave`, `create-group`, `create-channel`, `participants`, `admin-log`,
  `kick`/`unban`, `promote`, `slow-mode`, `forum`, `delete-history`, `archive`/`unarchive`,
  `create-invite`/`invites`/`invite`/`edit-invite`/`revoke-invite`, `join-invite`/`check-invite`,
  `invite-importers`, `join-request`/`join-requests-hide`.
- **Contacts** — `contacts`, `search-contacts`, `add-contact`, `delete-contact`, `block`/`unblock`,
  `common-chats`, `set-profile`, `set-username`, `full-user`, `set-profile-photo`/`set-channel-photo`/`set-chat-photo`.
- **Notifications** — `notify`, `mute`/`unmute`.
- **Stats** — `stats`, `mg-stats`.
- **Topics** — `create-topic`, `rename-topic`, `close-topic`/`reopen-topic`, `pin-topic`.
- **Account/misc** — `password`, `app-config`, `nearest-dc`, `cdn-config`, `pinned-dialogs`,
  `chat-about`, `full-channel`, `full-chat`, `edit-data`, `user-photos`, `peer-dialogs`,
  `sticker-set`/`sticker-set-id`, `all-stickers`, `search-stickers`.
- **Stories** — `stories`, `archive-stories`, `read-stories`, `react-story`, `send-story`.
- **Bots** — `inline-query`, `send-inline`, `callback`.
- **Business** — `business-bots`, `quick-replies`, `chat-links`, `resolve-link`.
- **Digests** — `catch-up`, `export`.
- **Calls** — `discard-call`, `group-join`, `group-leave`.
- **Gifts** — `gifts`, `gift-options`, `saved-gifts`, `unique-gift`, `gift-collections`.
- **Any method** — `call <method> ['<params-json>']` invokes any Telegram API method from named
  JSON through the generated [`rtd-json`](../rtd-json) bridge (nested values carry their own
  `@type`); `invoke` remains as the lower-level `{"@type","body"}` escape hatch.

Example:

```console
rtd-tg send @alice "hello" --silent
rtd-tg history @somegroup --topic 12 --limit 30
rtd-tg call messages.sendMessage '{"peer":{"@type":"inputPeerSelf"},"message":"hi","random_id":1}'
```

## MCP server

`rtd-tgmcp` speaks newline-delimited JSON-RPC 2.0 on standard input/output and connects lazily on
the first tool call.

```console
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | rtd-tgmcp
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | rtd-tgmcp
```

## Configuration

| Variable | Effect | Default |
|---|---|---|
| `RTD_AGENT_SESSION` | Session file path | `rtd-agent.session` |
| `RTD_AGENT_DC` | Home datacenter id | `2` |
| `SOCKS5_PROXY` / `RTD_AGENT_PROXY` | Route connections through a SOCKS5 proxy (`host:port`, `socks5://`, or `socks5h://`) | none |
| `RTD_AGENT_API_ID` / `RTD_AGENT_API_HASH` | Application credentials | public TDesktop app |
| `TG_API_ID` / `TG_API_HASH` | Fallback credentials | |
| `TELEGRAM_API_ID` / `TELEGRAM_API_HASH` | Fallback credentials | |

> The bundled public TDesktop `api_id` is frequently rejected with
> `API_ID_PUBLISHED_FLOOD` on login. Set your own `RTD_AGENT_API_ID`/`RTD_AGENT_API_HASH`
> (from <https://my.telegram.org>) for real logins.

## Status

Under active construction. Implemented: account bootstrap and login, DC routing, the multiplexed
push runtime, read/messaging/media/admin/contacts/topics/stories/bots/business/digest/call/gift
operations, the MCP server, and universal named-JSON method access through the generated
`rtd-json` bridge. Still pending per the plan: secret chats, gift mutations, and assorted deferred
operations (see `tasks.md`).
