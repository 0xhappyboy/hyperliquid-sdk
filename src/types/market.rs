use serde::Serialize;

use crate::types::order::OrderType;

#[derive(Debug, Clone, Serialize)]
pub struct MarketOrderRequest {
    pub coin: String,
    pub is_buy: bool,
    pub sz: String,
    pub order_type: OrderType,
    pub reduce_only: bool,
    pub cloid: Option<String>,
}
