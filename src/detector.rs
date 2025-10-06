//! Arbitrage opportunity detection logic

use crate::config::Config;
use crate::dex::DexPriceFetcher;
use crate::types::{ArbitrageOpportunity, TokenPair};
use anyhow::Result;
use chrono::Utc;

pub struct ArbitrageDetector {
    price_fetcher: DexPriceFetcher,
    config: Config,
    token_pairs: Vec<TokenPair>,
}

impl ArbitrageDetector {
    pub fn new(config: Config) -> Result<Self> {
        let price_fetcher = DexPriceFetcher::new(
            &config.rpc_url,
            &config.exchanges.uniswap_v3_router, // Use from config
            &config.exchanges.quickswap_router,
            config.fixed_trade_amount_eth,
        )?;

        // Define token pairs to monitor
        let token_pairs = vec![
            TokenPair {
                base: config.tokens.weth.clone(),
                quote: config.tokens.usdc.clone(),
                base_symbol: "WETH".to_string(),
                quote_symbol: "USDC".to_string(),
            },
            TokenPair {
                base: config.tokens.wbtc.clone(),
                quote: config.tokens.usdc.clone(),
                base_symbol: "WBTC".to_string(),
                quote_symbol: "USDC".to_string(),
            },
        ];

        Ok(Self {
            price_fetcher,
            config,
            token_pairs,
        })
    }

    pub async fn scan_opportunities(&self) -> Result<Vec<ArbitrageOpportunity>> {
        let mut opportunities = Vec::new();

        for token_pair in &self.token_pairs {
            match self.check_pair_opportunity(token_pair).await {
                Ok(Some(opportunity)) => {
                    opportunities.push(opportunity);
                }
                Ok(None) => {
                    tracing::debug!(
                        "No opportunity found for {}/{}",
                        token_pair.base_symbol,
                        token_pair.quote_symbol
                    );
                }
                Err(e) => {
                    tracing::error!(
                        "Error checking pair {}/{}: {}",
                        token_pair.base_symbol,
                        token_pair.quote_symbol,
                        e
                    );
                }
            }
        }

        Ok(opportunities)
    }

    async fn check_pair_opportunity(
        &self,
        token_pair: &TokenPair,
    ) -> Result<Option<ArbitrageOpportunity>> {
        let quotes = self.price_fetcher.get_all_prices(token_pair).await?;

        if quotes.len() < 2 {
            tracing::warn!(
                "Not enough quotes for {}/{} (got {})",
                token_pair.base_symbol,
                token_pair.quote_symbol,
                quotes.len()
            );
            return Ok(None);
        }

        // Find highest and lowest prices
        let mut sorted_quotes = quotes;
        sorted_quotes.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());

        let lowest = &sorted_quotes[0];
        let highest = &sorted_quotes[sorted_quotes.len() - 1];

        // Ensure prices are positive
        if lowest.price <= 0.0 || highest.price <= 0.0 {
            tracing::warn!("Invalid prices detected (non-positive)");
            return Ok(None);
        }

        // Calculate price difference percentage
        let price_diff_percent = ((highest.price - lowest.price) / lowest.price) * 100.0;

        // Calculate simulated profit
        // This is the gross profit before gas costs
        let gross_profit_usd = highest.price - lowest.price;

        // Net profit after gas costs
        let net_profit_usd = gross_profit_usd - self.config.gas_cost_simulation_usd;

        tracing::debug!(
            "{}/{} | Buy: {} @ ${:.4} | Sell: {} @ ${:.4} | Diff: {:.2}% | Net: ${:.2}",
            token_pair.base_symbol,
            token_pair.quote_symbol,
            lowest.exchange,
            lowest.price,
            highest.exchange,
            highest.price,
            price_diff_percent,
            net_profit_usd
        );

        // Check if opportunity meets minimum threshold
        if net_profit_usd >= self.config.minimum_profit_threshold_usd {
            let opportunity = ArbitrageOpportunity {
                timestamp: Utc::now(),
                base_token: token_pair.base_symbol.clone(),
                quote_token: token_pair.quote_symbol.clone(),
                buy_exchange: lowest.exchange.clone(),
                sell_exchange: highest.exchange.clone(),
                buy_price: lowest.price,
                sell_price: highest.price,
                price_difference_percent: price_diff_percent,
                trade_amount_eth: self.config.fixed_trade_amount_eth,
                simulated_profit_usd: gross_profit_usd,
                gas_cost_usd: self.config.gas_cost_simulation_usd,
                net_profit_usd,
            };

            Ok(Some(opportunity))
        } else {
            Ok(None)
        }
    }
}
