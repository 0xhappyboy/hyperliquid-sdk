use futures_util::{SinkExt, StreamExt};
use hex;
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde_json::json;
use sha2::Sha256;
use std::time::Duration;
use tokio_tungstenite::connect_async;
use tungstenite::Message;

use crate::types::account::AccountInfo;
use crate::types::market::MarketOrderRequest;
use crate::types::order::{OrderInfo, OrderRequest, OrderStatusResponse, OrderType};
use crate::types::price::PriceData;
use crate::types::response::ApiResponse;
use crate::types::trade::{AssetPosition, Side, TradeResult};
use crate::types::websocket::WebSocketMessage;

type HmacSha256 = Hmac<Sha256>;

const BASE_URL: &str = "https://api.hyperliquid.xyz";
const WS_URL: &str = "wss://api.hyperliquid.xyz/ws";
const TIME_OUT: u64 = 10;

pub struct HyperliquidClient {
    http_client: Client,
    base_url: String,
    ws_url: String,
    api_key: Option<String>,
    secret_key: Option<String>,
}

impl HyperliquidClient {
    pub fn new() -> Result<Self, String> {
        match Client::builder()
            .timeout(Duration::from_secs(TIME_OUT))
            .build()
        {
            Ok(client) => {
                return Ok(Self {
                    http_client: client,
                    base_url: BASE_URL.to_string(),
                    ws_url: WS_URL.to_string(),
                    api_key: None,
                    secret_key: None,
                });
            }
            Err(_) => {
                return Err("create http client fail".to_string());
            }
        }
    }

    pub fn auth(mut self, api_key: String, secret_key: String) -> Self {
        self.api_key = Some(api_key);
        self.secret_key = Some(secret_key);
        self
    }

    /// create signature
    fn create_signature(
        &self,
        timestamp: u64,
        method: &str,
        path: &str,
        body: &str,
    ) -> Result<String, ()> {
        let secret_key = self.secret_key.as_ref().ok_or_else(|| {}).unwrap();
        let message = format!("{}{}{}{}", timestamp, method, path, body);
        let mut mac = HmacSha256::new_from_slice(secret_key.as_bytes())
            .map_err(|e| {})
            .unwrap();
        mac.update(message.as_bytes());
        let result = mac.finalize();
        let signature = hex::encode(result.into_bytes());
        Ok(signature)
    }

    /// send verify request
    async fn send_verify_request<T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        endpoint: &str,
        body: serde_json::Value,
    ) -> Result<T, ()> {
        let api_key = self.api_key.as_ref().ok_or_else(|| {}).unwrap();
        let timestamp = chrono::Utc::now().timestamp_millis() as u64;
        let signature = self.create_signature(timestamp, method, endpoint, &body.to_string());
        let url = format!("{}{}", self.base_url, endpoint);
        let response = self
            .http_client
            .request(method.parse().unwrap(), &url)
            .header("X-API-KEY", api_key)
            .header("X-SIGNATURE", signature.unwrap())
            .header("X-TIMESTAMP", timestamp.to_string())
            .json(&body)
            .send()
            .await
            .unwrap();
        let api_response: ApiResponse<T> = response.json().await.unwrap();
        Ok(api_response.response)
    }

    /// get price by symbol
    pub async fn get_price_by_symbol(&self, symbol: &str) -> Result<f64, ()> {
        let url = format!("{}/info", self.base_url);
        let payload = json!({
            "type": "ticker",
            "coins": [symbol],
        });
        let response = self
            .http_client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .unwrap();
        if !response.status().is_success() {
            // response statuc error
        }
        let price_data: Vec<PriceData> = response.json().await.unwrap();
        price_data
            .first()
            .and_then(|data| data.mid.or(data.last))
            .ok_or_else(|| {})
    }

    /// limit order
    pub async fn place_limit_order(
        &self,
        symbol: &str,
        side: Side,
        size: f64,
        price: f64,
        reduce_only: bool,
    ) -> Result<OrderStatusResponse, ()> {
        let endpoint = "/exchange";
        let order = OrderRequest {
            coin: symbol.to_string(),
            is_buy: matches!(side, Side::Buy),
            sz: size.to_string(),
            limit_px: price.to_string(),
            order_type: OrderType::Limit,
            reduce_only,
            cloid: None,
        };
        let payload = json!({
            "action": "order",
            "order": order,
        });
        let response: TradeResult = self.send_verify_request("POST", endpoint, payload).await?;
        response.data.statuses.into_iter().next().ok_or_else(|| {})
    }

    /// current market price order
    pub async fn place_current_market_price_order(
        &self,
        symbol: &str,
        side: Side,
        size: f64,
        reduce_only: bool,
    ) -> Result<OrderStatusResponse, ()> {
        let endpoint = "/exchange";
        let order = MarketOrderRequest {
            coin: symbol.to_string(),
            is_buy: matches!(side, Side::Buy),
            sz: size.to_string(),
            order_type: OrderType::Market,
            reduce_only,
            cloid: None,
        };
        let payload = json!({
            "action": "order",
            "order": order,
        });
        let response: TradeResult = self.send_verify_request("POST", endpoint, payload).await?;
        response.data.statuses.into_iter().next().ok_or_else(|| {})
    }

    /// open long position
    pub async fn open_long_position(
        &self,
        symbol: &str,
        size: f64,
        price: f64,
        order_type: OrderType,
    ) -> Result<OrderStatusResponse, ()> {
        self.place_limit_order(symbol, Side::Buy, size, price, false)
            .await
    }

    /// open short position
    pub async fn open_short_position(
        &self,
        symbol: &str,
        size: f64,
        price: f64,
        order_type: OrderType,
    ) -> Result<OrderStatusResponse, ()> {
        self.place_limit_order(symbol, Side::Sell, size, price, false)
            .await
    }

    /// get current account information
    pub async fn get_account_info(&self) -> Result<AccountInfo, ()> {
        let endpoint = "/info";
        let payload = json!({
            "type": "account",
            "user": self.api_key.as_ref().ok_or_else(|| {
                // the API key is empty.
            }).unwrap(),
        });
        let response = self
            .http_client
            .post(&format!("{}{}", self.base_url, endpoint))
            .json(&payload)
            .send()
            .await
            .unwrap();
        if !response.status().is_success() {
            return Err(());
        }
        let account_info: AccountInfo = response.json().await.unwrap();
        Ok(account_info)
    }

    /// get the current position
    pub async fn get_current_positions(&self) -> Result<Vec<AssetPosition>, ()> {
        let account_info = self.get_account_info().await.unwrap();
        Ok(account_info.asset_positions)
    }

    /// get open order info
    pub async fn get_open_orders(&self) -> Result<Vec<OrderInfo>, ()> {
        let endpoint = "/info";
        let payload = json!({
            "type": "openOrders",
            "user": self.api_key.as_ref().ok_or_else(||{}).unwrap(),
        });
        let response = self
            .http_client
            .post(&format!("{}{}", self.base_url, endpoint))
            .json(&payload)
            .send()
            .await
            .unwrap();
        if !response.status().is_success() {
            return Err(());
        }
        let orders: Vec<OrderInfo> = response.json().await.unwrap();
        Ok(orders)
    }

    /// cancel order
    pub async fn cancel_order(&self, order_id: u64) -> Result<OrderStatusResponse, ()> {
        let endpoint = "/exchange";
        let payload = json!({
            "action": "cancel",
            "oid": order_id,
        });
        let response: TradeResult = self
            .send_verify_request("POST", endpoint, payload)
            .await
            .unwrap();
        response.data.statuses.into_iter().next().ok_or_else(|| {})
    }

    /// modify order
    pub async fn modify_order(
        &self,
        order_id: u64,
        new_size: Option<f64>,
        new_price: Option<f64>,
    ) -> Result<OrderStatusResponse, ()> {
        let endpoint = "/exchange";
        let mut modifications = serde_json::Map::new();
        modifications.insert("oid".to_string(), json!(order_id));
        if let Some(size) = new_size {
            modifications.insert("sz".to_string(), json!(size.to_string()));
        }
        if let Some(price) = new_price {
            modifications.insert("limit_px".to_string(), json!(price.to_string()));
        }
        let payload = json!({
            "action": "modify",
            "modifications": modifications,
        });
        let response: TradeResult = self.send_verify_request("POST", endpoint, payload).await?;
        response.data.statuses.into_iter().next().ok_or_else(|| {})
    }

    /// set leverage
    pub async fn set_leverage(&self, symbol: &str, leverage: u32) -> Result<(), ()> {
        let endpoint = "/exchange";
        let payload = json!({
            "action": "updateLeverage",
            "coin": symbol,
            "leverage": leverage,
        });
        let _: serde_json::Value = self.send_verify_request("POST", endpoint, payload).await?;
        Ok(())
    }

    /// get transaction pair information
    pub async fn get_transaction_pair_info(&self) -> Result<Vec<serde_json::Value>, ()> {
        let endpoint = "/info";
        let payload = json!({
            "type": "meta",
        });
        let response = self
            .http_client
            .post(&format!("{}{}", self.base_url, endpoint))
            .json(&payload)
            .send()
            .await
            .unwrap();
        if !response.status().is_success() {
            return Err(());
        }
        let instruments: Vec<serde_json::Value> = response.json().await.unwrap();
        Ok(instruments)
    }

    /// WebSocket subscription price
    pub async fn ws_subscription_price(&self, symbols: Vec<String>) -> Result<(), ()> {
        let (ws_stream, _) = connect_async(&self.ws_url).await.unwrap();
        let (mut write, mut read) = ws_stream.split();

        let subscribe_message = json!({
            "method": "subscribe",
            "subscription": {
                "type": "ticker",
                "coins": symbols,
            }
        });
        write
            .send(Message::Text(subscribe_message.to_string().into()))
            .await
            .unwrap();
        tokio::spawn(async move {
            while let Some(message) = read.next().await {
                match message {
                    Ok(Message::Text(text)) => {
                        if let Ok(ws_message) = serde_json::from_str::<WebSocketMessage>(&text) {
                            if ws_message.channel == "ticker" {
                                // price update
                            }
                        }
                    }
                    Ok(Message::Ping(_)) => {}
                    Ok(Message::Close(_)) => {
                        // close
                        break;
                    }
                    Err(e) => {
                        // error
                        break;
                    }
                    _ => {}
                }
            }
        });
        Ok(())
    }
}

impl Default for HyperliquidClient {
    fn default() -> Self {
        HyperliquidClient::new().unwrap()
    }
}
