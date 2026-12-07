# agent-mcp Specification

## Purpose
Defines `rtd-tgmcp`, a Model Context Protocol server that exposes the account operation layer
to AI agents as tools over stdio, with safe-by-default annotations and push notifications.

## Requirements

### Requirement: MCP server over stdio

The server SHALL speak the Model Context Protocol over standard input/output using JSON-RPC, and
SHALL implement initialization, capability discovery and tool invocation.

#### Scenario: Initialization handshake
- **WHEN** a client sends an initialize request
- **THEN** the server replies with its protocol version, capabilities and server information

#### Scenario: Tool discovery
- **WHEN** a client lists tools
- **THEN** the server returns each available operation with its name, description and input schema

### Requirement: Operation-to-tool mapping

The server SHALL expose each account operation as a tool whose input schema describes its
arguments and whose result is returned as structured content, so a tool can be invoked without
out-of-band knowledge.

#### Scenario: Tool invocation returns structured content
- **WHEN** a client invokes a tool with valid arguments
- **THEN** the server performs the operation and returns its structured result

#### Scenario: Invalid arguments are rejected
- **WHEN** a tool is invoked with arguments that do not match its schema
- **THEN** the server returns an error result without performing the operation

### Requirement: Tool safety annotations

The server SHALL mark each tool as read-only or destructive according to whether it changes
account state, and SHALL support a server-side dry-run mode for mutating tools.

#### Scenario: Destructive tool is annotated
- **WHEN** a client lists tools
- **THEN** tools that change account state are marked destructive and read-only tools are so marked

### Requirement: Single long-lived account session

The server SHALL maintain one authorized account session for its lifetime, reconnecting on
connection loss and refreshing session salts as they expire, so it does not require re-login per
invocation.

#### Scenario: Session survives a transport drop
- **WHEN** the connection is lost and then restored
- **THEN** the server resumes serving tool calls without a fresh login

### Requirement: Push notifications

The server SHALL deliver newly received messages and relevant updates to the client as MCP
notifications, without requiring the client to poll, in addition to serving tool calls.

#### Scenario: Notification on new message
- **WHEN** a message arrives for a chat the client is subscribed to
- **THEN** the server emits a notification for it while remaining responsive to tool calls

### Requirement: Concurrent tool calls

The server SHALL remain responsive while a long-running tool call is in progress and SHALL
serialize access to the underlying single connection.

#### Scenario: A call does not block discovery
- **WHEN** a long-running tool call is in flight
- **THEN** the server still answers other protocol requests

### Requirement: Universal named-JSON method access

The server SHALL expose a tool that invokes any Telegram API method given as a method name and a
named parameter object, so every method is reachable without a dedicated per-method tool.

#### Scenario: Any method is callable
- **WHEN** the universal tool is invoked with a method name and named parameters
- **THEN** the server builds and sends the corresponding request and returns its structured result

#### Scenario: Unknown method is rejected
- **WHEN** the universal tool names a method that does not exist
- **THEN** the server returns an error result without sending a request
