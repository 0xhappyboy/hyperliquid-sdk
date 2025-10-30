use serde::Deserialize;

use crate::types::trade::TradeResult;

#[derive(Debug, Clone, Deserialize)]
pub struct ApiResponse<T> {
    pub status: String,
    pub response: T,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradeResponse {
    pub status: String,
    pub response: TradeResult,
}
