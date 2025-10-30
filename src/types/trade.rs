use serde::{Deserialize, Serialize};

use crate::types::order::{OrderStatusResponse, OrderType};
use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContractType {
    Perpetual,
}

#[derive(Debug, Clone, Copy, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
pub enum PositionSide {
    Long = 1,
    Short = -1,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenPositionRequest {
    pub coin: String,
    pub is_buy: bool,
    pub sz: String,
    pub limit_px: String,
    pub order_type: OrderType,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarginSummary {
    pub account_value: String,
    pub total_margin_used: String,
    pub total_ntl_pos: String,
    pub total_raw_usd: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CrossMarginSummary {
    pub account_value: f64,
    pub total_margin_used: f64,
    pub total_ntl_pos: f64,
    pub total_raw_usd: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetPosition {
    pub coin: String,
    pub position: Position,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Position {
    pub coin: String,
    pub szi: String,
    pub entry_px: String,
    pub position_value: String,
    pub unrealized_pnl: String,
    pub return_on_equity: String,
    pub liquidation_px: Option<String>,
    pub margin_used: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradeResult {
    pub type_field: String,
    pub data: TradeData,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradeData {
    pub statuses: Vec<OrderStatusResponse>,
}
