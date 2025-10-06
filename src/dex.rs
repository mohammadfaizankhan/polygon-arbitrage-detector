//! DEX price fetching logic for Uniswap V3 and QuickSwap

use crate::types::{PriceQuote, TokenPair};
use anyhow::{Context, Result};
use ethers::prelude::*;
use std::sync::Arc;

// Uniswap V3 Quoter ABI
abigen!(
    IQuoter,
    r#"[
        function quoteExactInputSingle(address tokenIn, address tokenOut, uint24 fee, uint256 amountIn, uint160 sqrtPriceLimitX96) external returns (uint256 amountOut)
    ]"#
);

// Uniswap V2 Router ABI (for QuickSwap)
abigen!(
    IUniswapV2Router,
    r#"[
        function getAmountsOut(uint256 amountIn, address[] path) external view returns (uint256[] amounts)
    ]"#
);

pub struct DexPriceFetcher {
    #[allow(dead_code)]
    provider: Arc<Provider<Http>>,
    uniswap_quoter: IQuoter<Provider<Http>>,
    quickswap_router: IUniswapV2Router<Provider<Http>>,
    trade_amount_wei: U256,
}

impl DexPriceFetcher {
    pub fn new(
        rpc_url: &str,
        uniswap_quoter_address: &str,
        quickswap_router_address: &str,
        trade_amount_eth: f64,
    ) -> Result<Self> {
        let provider =
            Provider::<Http>::try_from(rpc_url).context("Failed to create HTTP provider")?;
        let provider = Arc::new(provider);

        let uniswap_addr: Address = uniswap_quoter_address
            .parse()
            .context("Invalid Uniswap quoter address")?;
        let quickswap_addr: Address = quickswap_router_address
            .parse()
            .context("Invalid QuickSwap router address")?;

        let uniswap_quoter = IQuoter::new(uniswap_addr, provider.clone());
        let quickswap_router = IUniswapV2Router::new(quickswap_addr, provider.clone());

        let trade_amount_wei = ethers::utils::parse_ether(trade_amount_eth.to_string())
            .context("Failed to parse trade amount")?;

        Ok(Self {
            provider,
            uniswap_quoter,
            quickswap_router,
            trade_amount_wei,
        })
    }

    /// Fetch price from Uniswap V3 with retry logic
    pub async fn get_uniswap_v3_price(&self, token_in: &str, token_out: &str) -> Result<f64> {
        let token_in_addr: Address = token_in.parse()?;
        let token_out_addr: Address = token_out.parse()?;

        // Try multiple fee tiers (3000 = 0.3%, 500 = 0.05%, 10000 = 1%)
        let fee_tiers = [3000u32, 500u32, 10000u32];

        for fee in fee_tiers {
            match self
                .uniswap_quoter
                .quote_exact_input_single(
                    token_in_addr,
                    token_out_addr,
                    fee,
                    self.trade_amount_wei,
                    U256::zero(),
                )
                .call()
                .await
            {
                Ok(amount_out) => {
                    let price = self.calculate_price(amount_out, token_out);
                    tracing::debug!(
                        "Uniswap V3 price (fee {}): {} -> {} = {}",
                        fee,
                        token_in,
                        token_out,
                        price
                    );
                    return Ok(price);
                }
                Err(e) => {
                    tracing::debug!("Failed with fee tier {}: {}", fee, e);
                    continue;
                }
            }
        }

        anyhow::bail!("Failed to get Uniswap V3 price for all fee tiers")
    }

    /// Fetch price from QuickSwap with retry logic
    pub async fn get_quickswap_price(&self, token_in: &str, token_out: &str) -> Result<f64> {
        let token_in_addr: Address = token_in.parse()?;
        let token_out_addr: Address = token_out.parse()?;

        let path = vec![token_in_addr, token_out_addr];

        let amounts = self
            .quickswap_router
            .get_amounts_out(self.trade_amount_wei, path)
            .call()
            .await
            .context("Failed to get QuickSwap quote")?;

        let amount_out = amounts
            .get(1)
            .copied()
            .context("Invalid QuickSwap response")?;

        let price = self.calculate_price(amount_out, token_out);

        tracing::debug!("QuickSwap price: {} -> {} = {}", token_in, token_out, price);

        Ok(price)
    }

    /// Calculate price based on output amount and token decimals
    fn calculate_price(&self, amount_out: U256, token_out: &str) -> f64 {
        // USDC has 6 decimals, most others have 18
        let decimals = if token_out == "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174" {
            6
        } else {
            18
        };

        let divisor = 10_f64.powi(decimals);
        amount_out.as_u128() as f64 / divisor
    }

    /// Fetch all available prices for a token pair
    pub async fn get_all_prices(&self, token_pair: &TokenPair) -> Result<Vec<PriceQuote>> {
        let mut quotes = Vec::new();

        // Get Uniswap V3 price
        match self
            .get_uniswap_v3_price(&token_pair.base, &token_pair.quote)
            .await
        {
            Ok(price) => {
                quotes.push(PriceQuote {
                    exchange: "Uniswap V3".to_string(),
                    price,
                    token_pair: token_pair.clone(),
                });
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to get Uniswap V3 price for {}/{}: {}",
                    token_pair.base,
                    token_pair.quote,
                    e
                );
            }
        }

        // Get QuickSwap price
        match self
            .get_quickswap_price(&token_pair.base, &token_pair.quote)
            .await
        {
            Ok(price) => {
                quotes.push(PriceQuote {
                    exchange: "QuickSwap".to_string(),
                    price,
                    token_pair: token_pair.clone(),
                });
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to get QuickSwap price for {}/{}: {}",
                    token_pair.base,
                    token_pair.quote,
                    e
                );
            }
        }

        if quotes.is_empty() {
            anyhow::bail!("No price quotes available for token pair");
        }

        Ok(quotes)
    }
}
