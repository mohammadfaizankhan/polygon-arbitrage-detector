//! Database operations for logging arbitrage opportunities

use crate::types::ArbitrageOpportunity;
use anyhow::{Context, Result};
use sqlx::SqlitePool;
use std::path::Path;

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        // Remove "sqlite:" prefix if present
        let db_path = database_url.strip_prefix("sqlite:").unwrap_or(database_url);

        // Convert to absolute path if relative
        let absolute_path = if Path::new(db_path).is_absolute() {
            db_path.to_string()
        } else {
            // Get current directory and append db_path
            let current_dir = std::env::current_dir().context("Failed to get current directory")?;
            current_dir.join(db_path).to_string_lossy().to_string()
        };

        // Ensure parent directory exists
        let path = Path::new(&absolute_path);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
            }
        }

        // Create connection string
        let connection_string = format!("sqlite:{}", absolute_path);

        println!("Attempting to connect to database at: {}", absolute_path);

        let pool = SqlitePool::connect(&connection_string)
            .await
            .with_context(|| format!("Failed to connect to database: {}", connection_string))?;

        let db = Self { pool };
        db.create_table().await?;

        Ok(db)
    }

    async fn create_table(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS arbitrage_opportunities (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                base_token TEXT NOT NULL,
                quote_token TEXT NOT NULL,
                buy_exchange TEXT NOT NULL,
                sell_exchange TEXT NOT NULL,
                buy_price REAL NOT NULL,
                sell_price REAL NOT NULL,
                price_difference_percent REAL NOT NULL,
                trade_amount_eth REAL NOT NULL,
                simulated_profit_usd REAL NOT NULL,
                gas_cost_usd REAL NOT NULL,
                net_profit_usd REAL NOT NULL
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn log_opportunity(&self, opportunity: &ArbitrageOpportunity) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO arbitrage_opportunities (
                timestamp, base_token, quote_token, buy_exchange, sell_exchange,
                buy_price, sell_price, price_difference_percent, trade_amount_eth,
                simulated_profit_usd, gas_cost_usd, net_profit_usd
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(opportunity.timestamp.to_rfc3339())
        .bind(&opportunity.base_token)
        .bind(&opportunity.quote_token)
        .bind(&opportunity.buy_exchange)
        .bind(&opportunity.sell_exchange)
        .bind(opportunity.buy_price)
        .bind(opportunity.sell_price)
        .bind(opportunity.price_difference_percent)
        .bind(opportunity.trade_amount_eth)
        .bind(opportunity.simulated_profit_usd)
        .bind(opportunity.gas_cost_usd)
        .bind(opportunity.net_profit_usd)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
