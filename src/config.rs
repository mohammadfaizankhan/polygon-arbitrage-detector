//! Configuration management

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub rpc_url: String,
    pub scan_interval_seconds: u64,
    pub minimum_profit_threshold_usd: f64,
    pub fixed_trade_amount_eth: f64,
    pub gas_cost_simulation_usd: f64,
    pub database_url: String,
    pub tokens: TokenConfig,
    pub exchanges: ExchangeConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenConfig {
    pub weth: String,
    pub usdc: String,
    pub wbtc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeConfig {
    pub uniswap_v3_router: String,
    pub quickswap_router: String,
}

impl Config {
    pub fn load() -> Result<Self> {
        dotenv::dotenv().ok();

        let config_str = std::fs::read_to_string("config/config.toml")?;
        let mut config: Config = toml::from_str(&config_str)?;

        // Override with environment variables
        if let Ok(rpc_url) = env::var("POLYGON_RPC_URL") {
            config.rpc_url = rpc_url;
        }

        if let Ok(db_url) = env::var("DATABASE_URL") {
            config.database_url = db_url;
        }

        Ok(config)
    }
}
