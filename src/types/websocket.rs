use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct WebSocketMessage {
    pub channel: String,
    pub data: serde_json::Value,
}
