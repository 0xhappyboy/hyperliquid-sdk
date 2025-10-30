use serde::{Deserialize, Serialize};

use crate::types::trade::Side;

#[derive(Debug, Clone, Deserialize)]
pub struct OrderInfo {
    pub coin: String,
    pub side: Side,
    pub limit_px: String,
    pub sz: String,
    pub filled_sz: String,
    pub avg_fill_px: String,
    pub order_type: OrderType,
    pub reduce_only: bool,
    pub timestamp: u64,
    pub oid: u64,
    pub status: OrderStatus,
}

#[derive(Debug, Clone, Deserialize)]
pub enum OrderStatus {
    Open,
    Filled,
    Cancelled,
    Rejected,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderRequest {
    pub coin: String,
    pub is_buy: bool,
    pub sz: String,
    pub limit_px: String,
    pub order_type: OrderType,
    pub reduce_only: bool,
    pub cloid: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrderStatusResponse {
    pub error: Option<String>,
    pub status: String,
    pub order_id: Option<u64>,
}
