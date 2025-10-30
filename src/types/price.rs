use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PriceData {
    pub coin: String,
    pub mid: Option<f64>,
    pub ask: Option<f64>,
    pub bid: Option<f64>,
    pub last: Option<f64>,
    pub time: Option<u64>,
}
