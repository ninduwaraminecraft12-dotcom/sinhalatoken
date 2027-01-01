//! Pure-Rust MCP JSON-RPC 2.0 router for SinhalaToken.

use crate::json::JsonValue;
use crate::{analyze_text, benchmark_json, compare_pair};

pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";
pub const MCP_SERVER_NAME: &str = "sinhalatoken-mcp";

pub fn tools_schema() -> JsonValue {
    JsonValue::Arr(vec![
        JsonValue::obj()
            .with_field("name", JsonValue::Str("sinhalatoken_analyze".to_string()))
            .with_field(
                "description",
                JsonValue::Str(
                    "Analyze Sinhala, Singlish, Tamil, and English text for UTF-8 bytes, ZWJ conjuncts, estimated LLM tokens, and 1K-prompt USD cost."
                        .to_string(),
                ),
            )
            .with_field(
                "inputSchema",
                JsonValue::obj()
                    .with_field("type", JsonValue::Str("object".to_string()))
                    .with_field(
                        "properties",
                        JsonValue::obj().with_field(
                            "text",
                            JsonValue::obj().with_field("type", JsonValue::Str("string".to_string())),
                        ),
                    )
                    .with_field("required", JsonValue::Arr(vec![JsonValue::Str("text".to_string())])),
            ),
        JsonValue::obj()
            .with_field("name", JsonValue::Str("sinhalatoken_compare".to_string()))
            .with_field(
                "description",
                JsonValue::Str(
                    "Compare Sinhala (and optional Singlish) against equivalent English to compute the token tax multiplier."
                        .to_string(),
                ),
            )
            .with_field(
                "inputSchema",
                JsonValue::obj()
                    .with_field("type", JsonValue::Str("object".to_string()))
                    .with_field(
                        "properties",
                        JsonValue::obj()
                            .with_field("sinhala", JsonValue::obj().with_field("type", JsonValue::Str("string".to_string())))
                            .with_field("english", JsonValue::obj().with_field("type", JsonValue::Str("string".to_string())))
                            .with_field("singlish", JsonValue::obj().with_field("type", JsonValue::Str("string".to_string()))),
                    )
                    .with_field(
                        "required",
                        JsonValue::Arr(vec![
                            JsonValue::Str("sinhala".to_string()),
                            JsonValue::Str("english".to_string()),
                        ]),
                    ),
            ),
        JsonValue::obj()
            .with_field("name", JsonValue::Str("sinhalatoken_bench".to_string()))
            .with_field(
                "description",
                JsonValue::Str("Run the built-in Sinhala vs Singlish vs English token tax benchmark.".to_string()),
            )
            .with_field(
                "inputSchema",
                JsonValue::obj()
                    .with_field("type", JsonValue::Str("object".to_string()))
                    .with_field("properties", JsonValue::obj()),
            ),
    ])
}

fn rpc_ok(id: JsonValue, result: JsonValue) -> JsonValue {
    JsonValue::obj()
        .with_field("jsonrpc", JsonValue::Str("2.0".to_string()))
        .with_field("id", id)
        .with_field("result", result)
}

fn rpc_err(id: JsonValue, code: i32, msg: &str) -> JsonValue {
    JsonValue::obj()
        .with_field("jsonrpc", JsonValue::Str("2.0".to_string()))
        .with_field("id", id)
        .with_field(
            "error",
            JsonValue::obj()
                .with_field("code", JsonValue::Num(code as f64))
                .with_field("message", JsonValue::Str(msg.to_string())),
        )
}

fn tool_text(val: &JsonValue) -> JsonValue {
    JsonValue::obj()
        .with_field(
            "content",
            JsonValue::Arr(vec![JsonValue::obj()
                .with_field("type", JsonValue::Str("text".to_string()))
                .with_field("text", JsonValue::Str(val.to_json_string()))]),
        )
        .with_field("isError", JsonValue::Bool(false))
}

pub fn handle_mcp_message(raw: &str) -> Option<String> {
    let req = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => {
            return Some(rpc_err(JsonValue::Null, -32700, &format!("Parse error: {e}")).to_json_string());
        }
    };
    let id = req.get("id").cloned()?;
    let method = match req.get_str("method") {
        Some(m) => m,
        None => return Some(rpc_err(id, -32600, "Missing method").to_json_string()),
    };
    let params = req.get("params").cloned().unwrap_or_else(JsonValue::obj);

    let resp = match method {
        "initialize" => rpc_ok(
            id,
            JsonValue::obj()
                .with_field("protocolVersion", JsonValue::Str(MCP_PROTOCOL_VERSION.to_string()))
                .with_field("capabilities", JsonValue::obj().with_field("tools", JsonValue::obj()))
                .with_field(
                    "serverInfo",
                    JsonValue::obj()
                        .with_field("name", JsonValue::Str(MCP_SERVER_NAME.to_string()))
                        .with_field("version", JsonValue::Str(env!("CARGO_PKG_VERSION").to_string())),
                ),
        ),
        "ping" => rpc_ok(id, JsonValue::obj()),
        "tools/list" => rpc_ok(id, JsonValue::obj().with_field("tools", tools_schema())),
        "tools/call" => {
            let name = params.get_str("name").unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(JsonValue::obj);
            match name {
                "sinhalatoken_analyze" => {
                    let text = args.get_str("text").unwrap_or("");
                    rpc_ok(id, tool_text(&analyze_text(text).to_json()))
                }
                "sinhalatoken_compare" => {
                    let si = args.get_str("sinhala").unwrap_or("");
                    let en = args.get_str("english").unwrap_or("");
                    let sg = args.get_str("singlish");
                    rpc_ok(id, tool_text(&compare_pair(si, en, sg)))
                }
                "sinhalatoken_bench" => rpc_ok(id, tool_text(&benchmark_json())),
                other => rpc_err(id, -32601, &format!("Unknown tool: {other}")),
            }
        }
        other => rpc_err(id, -32601, &format!("Method not found: {other}")),
    };
    Some(resp.to_json_string())
}
