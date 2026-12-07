//! A minimal Model Context Protocol server over newline-delimited JSON-RPC.
//!
//! Implements the subset of MCP the agent client needs: `initialize`,
//! `tools/list`, `tools/call`, `ping` and the `notifications/initialized`
//! notification. [`handle`] performs an operation through an [`Invoker`], so a
//! tool call runs against the live runtime (or a fake in tests).

use serde_json::{Value, json};

use crate::dispatch;
use crate::ops::{self, Invoker, OpKind};

/// The MCP protocol version this server speaks.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// Handles one JSON-RPC message, dispatching `tools/call` through `invoker`.
///
/// Returns a response value for requests and `None` for notifications.
#[must_use]
pub fn handle(request: &Value, invoker: &mut impl Invoker) -> Option<Value> {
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
        "tools/call" => id.map(|id| success(Some(id), call(request, invoker))),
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
                "inputSchema": input_schema(spec.name),
                "annotations": {
                    "readOnlyHint": spec.kind == OpKind::Read,
                    "destructiveHint": spec.kind == OpKind::Destructive,
                }
            })
        })
        .collect()
}

/// Builds a tool's JSON Schema from its declared arguments.
fn input_schema(name: &str) -> Value {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();
    for (argument, kind, is_required) in crate::schema::tool_args(name) {
        properties.insert((*argument).to_owned(), kind.schema());
        if *is_required {
            required.push(Value::String((*argument).to_owned()));
        }
    }
    let mut schema = json!({ "type": "object", "properties": properties });
    if !required.is_empty() {
        schema["required"] = Value::Array(required);
    }
    schema
}

/// Handles a `tools/call` request.
fn call(request: &Value, invoker: &mut impl Invoker) -> Value {
    let name = request
        .pointer("/params/name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let arguments = request
        .pointer("/params/arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    match dispatch::call(name, &arguments, invoker) {
        Ok(text) => json!({
            "isError": false,
            "content": [{ "type": "text", "text": text }]
        }),
        Err(message) => json!({
            "isError": true,
            "content": [{ "type": "text", "text": message }]
        }),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{PROTOCOL_VERSION, handle};
    use crate::ops::Invoker;

    /// A fake invoker returning a `boolTrue`.
    struct Fake;

    impl Invoker for Fake {
        fn invoke(&mut self, _method: rtd_tg::Method) -> rtd_client::Result<rtd_tg::Object> {
            Ok(rtd_tg::Object::Bool(Box::new(rtd_tg::Bool::BoolTrue)))
        }
    }

    fn handle_with(request: &serde_json::Value) -> Option<serde_json::Value> {
        let mut fake = Fake;
        handle(request, &mut fake)
    }

    #[test]
    fn initialize_reports_protocol_and_tools_capability() {
        let request = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} });
        let response = handle_with(&request).expect("response");
        assert_eq!(response["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert!(response["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn tools_list_includes_the_registry() {
        let request = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
        let response = handle_with(&request).expect("response");
        let tools = response["result"]["tools"].as_array().expect("tools");
        assert!(tools.iter().any(|tool| tool["name"] == "help.getConfig"));
    }

    #[test]
    fn tools_list_populates_input_schemas() {
        let request = json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/list" });
        let response = handle_with(&request).expect("response");
        let tools = response["result"]["tools"].as_array().expect("tools");
        let send = tools
            .iter()
            .find(|tool| tool["name"] == "messages.sendMessage")
            .expect("sendMessage tool");
        let properties = &send["inputSchema"]["properties"];
        assert_eq!(properties["peer"]["type"], "string");
        assert_eq!(properties["schedule"]["type"], "integer");
        let required = send["inputSchema"]["required"]
            .as_array()
            .expect("required");
        assert!(required.iter().any(|value| value == "peer"));
        assert!(!required.iter().any(|value| value == "schedule"));
    }

    #[test]
    fn tools_call_dispatches_an_operation() {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": { "name": "help.getConfig", "arguments": {} }
        });
        let response = handle_with(&request).expect("response");
        assert_eq!(response["result"]["isError"], false);
        let text = response["result"]["content"][0]["text"]
            .as_str()
            .expect("text");
        assert!(text.contains("boolTrue"), "unexpected text: {text}");
    }

    #[test]
    fn unknown_tool_is_an_error_result() {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": { "name": "nope", "arguments": {} }
        });
        let response = handle_with(&request).expect("response");
        assert_eq!(response["result"]["isError"], true);
    }

    #[test]
    fn initialized_notification_has_no_reply() {
        let request = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        assert!(handle_with(&request).is_none());
    }

    #[test]
    fn unknown_method_is_an_error() {
        let request = json!({ "jsonrpc": "2.0", "id": 5, "method": "nope" });
        let response = handle_with(&request).expect("response");
        assert_eq!(response["error"]["code"], -32601);
    }
}
