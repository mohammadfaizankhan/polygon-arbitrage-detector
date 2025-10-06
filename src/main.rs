//! Polygon Arbitrage Opportunity Detector Bot
//! 
//! Detects arbitrage opportunities between DEXes and logs to database

use anyhow::Result;
use std::time::Duration;
use tokio::time::interval;
use tracing::{info, error};

mod config;
mod detector;
mod dex;
mod database;
mod types;

use config::Config;
use detector::ArbitrageDetector;
use database::Database;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = Config::load()?;
    info!("Starting Polygon Arbitrage Detector Bot");
    info!("Scanning interval: {} seconds", config.scan_interval_seconds);
    info!("Minimum profit threshold: ${}", config.minimum_profit_threshold_usd);

    // Initialize database
    let database = Database::new(&config.database_url).await?;
    info!("Database initialized");

    // Initialize detector
    let detector = ArbitrageDetector::new(config.clone())?;
    info!("Detector initialized");

    // Start detection loop
    let mut interval = interval(Duration::from_secs(config.scan_interval_seconds));

    loop {
        interval.tick().await;

        match detector.scan_opportunities().await {
            Ok(opportunities) => {
                if opportunities.is_empty() {
                    info!("No profitable opportunities found");
                } else {
                    info!("Found {} opportunities", opportunities.len());

                    for opportunity in opportunities {
                        // Log to database
                        if let Err(e) = database.log_opportunity(&opportunity).await {
                            error!("Failed to log opportunity: {}", e);
                        }

                        // Log to console
                        info!(
                            "💰 OPPORTUNITY: {}/{} | Buy: {} (${:.4}) | Sell: {} (${:.4}) | Profit: ${:.2}",
                            opportunity.base_token,
                            opportunity.quote_token,
                            opportunity.buy_exchange,
                            opportunity.buy_price,
                            opportunity.sell_exchange,
                            opportunity.sell_price,
                            opportunity.simulated_profit_usd
                        );
                    }
                }
            }
            Err(e) => {
                error!("Detection error: {}", e);
            }
        }
    }
}
