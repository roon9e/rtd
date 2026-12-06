# rtd-agent

A non-GUI Telegram client for scripts and AI agents, built on the [`rtd-client`](../rtd-client)
library. It ships two surfaces over one shared operation layer:

- **`rtd-tg`** — a command-line client that prints machine-readable JSON by default.
- **`rtd-tgmcp`** — a Model Context Protocol server over stdio, exposing the same operations as
  tools to AI agents.

The crate is under active construction; see
[`openspec/changes/add-agent-cli-mcp`](../../openspec/changes/add-agent-cli-mcp) for the full plan
and milestones.

## Build

```console
cargo build -p rtd-agent
```

## CLI

```console
rtd-tg help
rtd-tg version
rtd-tg config        # prints the resolved configuration as JSON
```

## MCP server

`rtd-tgmcp` speaks newline-delimited JSON-RPC 2.0 on standard input/output. A minimal session:

```console
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | rtd-tgmcp
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | rtd-tgmcp
```

## Configuration

| Variable | Effect | Default |
|---|---|---|
| `RTD_AGENT_SESSION` | Session file path | `rtd-agent.session` |
