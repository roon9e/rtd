//! A minimal Model Context Protocol server over newline-delimited JSON-RPC.
//!
//! Implements the subset of MCP the agent client needs: `initialize`,
//! `tools/list`, `tools/call`, `ping` and the `notifications/initialized`
//! notification. [`handle`] is pure, so the protocol can be exercised without a
//! subprocess; the `rtd-tgmcp` binary wraps it over standard input/output.

use serde_json::{Value, json};

use crate::ops::{self, OpKind};

/// The MCP protocol version this server speaks.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// Handles one JSON-RPC message.
///
/// Returns a response value for requests and `None` for notifications.
#[must_use]
pub fn handle(request: &Value) -> Option<Value> {
    let id = request.get("id").cloned();
    let method = request
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match method {
        "initialize" => id.map(|id| success(Some(id), initialize_result())),
        "notifications/initialized" => None,
        "ping" => id.map(|id| success(Some(id), json!({}))),
        "tools/list" => id.map(|id| success(Some(id), json!({ "tools": tools() }))),
        "tools/call" => id.map(|id| success(Some(id), call(request))),
        other => id.map(|id| error(Some(id), -32601, &format!("method not found: {other}"))),
    }
}

/// Builds a JSON-RPC success response.
fn success(id: Option<Value>, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id.unwrap_or(Value::Null), "result": result })
}

/// Builds a JSON-RPC error response.
fn error(id: Option<Value>, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id.unwrap_or(Value::Null),
        "error": { "code": code, "message": message }
    })
}

/// The `initialize` result.
fn initialize_result() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "rtd-tgmcp", "version": env!("CARGO_PKG_VERSION") }
    })
}

/// The tool descriptors, rendered from the operation registry.
fn tools() -> Vec<Value> {
    ops::registry()
        .iter()
        .map(|spec| {
            json!({
                "name": spec.name,
                "description": spec.description,
                "inputSchema": { "type": "object", "properties": {} },
                "annotations": {
                    "readOnlyHint": spec.kind == OpKind::Read,
                    "destructiveHint": spec.kind == OpKind::Destructive,
                }
            })
        })
        .collect()
}

/// Handles a `tools/call` request.
fn call(request: &Value) -> Value {
    let name = request
        .pointer("/params/name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    json!({
        "isError": true,
        "content": [{
            "type": "text",
            "text": format!("operation {name:?} is unavailable: no account is connected yet"),
        }]
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{PROTOCOL_VERSION, handle};

    #[test]
    fn initialize_reports_protocol_and_tools_capability() {
        let request = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} });
        let response = handle(&request).expect("response");
        assert_eq!(response["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert!(response["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn tools_list_includes_the_registry() {
        let request = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
        let response = handle(&request).expect("response");
        let tools = response["result"]["tools"].as_array().expect("tools");
        assert!(tools.iter().any(|tool| tool["name"] == "help.getConfig"));
    }

    #[test]
    fn initialized_notification_has_no_reply() {
        let request = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        assert!(handle(&request).is_none());
    }

    #[test]
    fn unknown_method_is_an_error() {
        let request = json!({ "jsonrpc": "2.0", "id": 3, "method": "nope" });
        let response = handle(&request).expect("response");
        assert_eq!(response["error"]["code"], -32601);
    }
}
