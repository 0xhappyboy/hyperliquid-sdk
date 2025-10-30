use serde::Deserialize;

use crate::types::trade::{AssetPosition, CrossMarginSummary, MarginSummary};

#[derive(Debug, Clone, Deserialize)]
pub struct AccountInfo {
    pub margin_summary: MarginSummary,
    pub asset_positions: Vec<AssetPosition>,
    pub cross_margin_summary: CrossMarginSummary,
}
