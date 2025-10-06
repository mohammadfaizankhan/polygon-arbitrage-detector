//! Type definitions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageOpportunity {
    pub timestamp: DateTime<Utc>,
    pub base_token: String,
    pub quote_token: String,
    pub buy_exchange: String,
    pub sell_exchange: String,
    pub buy_price: f64,
    pub sell_price: f64,
    pub price_difference_percent: f64,
    pub trade_amount_eth: f64,
    pub simulated_profit_usd: f64,
    pub gas_cost_usd: f64,
    pub net_profit_usd: f64,
}

impl ArbitrageOpportunity {
    /// Returns a human-readable summary of the opportunity
    #[allow(dead_code)]
    pub fn summary(&self) -> String {
        format!(
            "{}/{} | Buy {} @ ${:.4} | Sell {} @ ${:.4} | Profit: ${:.2} (net)",
            self.base_token,
            self.quote_token,
            self.buy_exchange,
            self.buy_price,
            self.sell_exchange,
            self.sell_price,
            self.net_profit_usd
        )
    }
}

#[derive(Debug, Clone)]
pub struct TokenPair {
    pub base: String,
    pub quote: String,
    pub base_symbol: String,
    pub quote_symbol: String,
}

#[derive(Debug, Clone)]
pub struct PriceQuote {
    pub exchange: String,
    pub price: f64,
    #[allow(dead_code)]
    pub token_pair: TokenPair,
}
