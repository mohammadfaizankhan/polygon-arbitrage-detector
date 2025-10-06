# Polygon Arbitrage Opportunity Detector Bot

A Rust-based bot that detects arbitrage opportunities between Uniswap V3 and QuickSwap on the Polygon network.

## Features

- **Multi-DEX Price Fetching**: Connects to Uniswap V3 and QuickSwap
- **Arbitrage Detection**: Compares prices and identifies profitable opportunities  
- **Simulated Profit Calculation**: Calculates profits with gas cost simulation
- **Database Logging**: Stores all opportunities in SQLite database
- **Configuration Management**: Easy configuration via TOML file

## Requirements

- Rust 1.70+ 
- SQLite (automatically handled)
- Polygon RPC access

## Quick Start

### 1. Clone and Setup

```bash
git clone <repository_url>
cd polygon_arbitrage_detector

# Copy environment file
cp .env.example .env

# Edit .env with your RPC URL (optional - uses default public RPC)
nano .env
```

### 2. Configure Settings

Edit `config/config.toml` to adjust:
- Scan interval (default: 30 seconds)
- Minimum profit threshold (default: $5)
- Trade amount for simulation (default: 1 ETH)

### 3. Run the Bot

```bash
# Install dependencies and run
cargo run
```

### 4. View Results

```bash
# Check console output for real-time opportunities
# Database is automatically created as 'arbitrage_opportunities.db'

# View database contents
sqlite3 arbitrage_opportunities.db "SELECT * FROM arbitrage_opportunities ORDER BY timestamp DESC LIMIT 10;"
```

## Configuration

### config/config.toml
```toml
# Scan every 30 seconds
scan_interval_seconds = 30

# Minimum $5 profit to log opportunity
minimum_profit_threshold_usd = 5.0

# Always simulate with 1 ETH trade
fixed_trade_amount_eth = 1.0

# Simplified gas cost simulation
gas_cost_simulation_usd = 2.0
```

### Environment Variables (.env)
```bash
# Use your preferred RPC endpoint
POLYGON_RPC_URL=https://polygon-rpc.com

# SQLite database file location
DATABASE_URL=sqlite:arbitrage_opportunities.db
```

## Database Schema

```sql
CREATE TABLE arbitrage_opportunities (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp TEXT NOT NULL,
    base_token TEXT NOT NULL,        -- WETH, WBTC
    quote_token TEXT NOT NULL,       -- USDC
    buy_exchange TEXT NOT NULL,      -- Uniswap V3, QuickSwap  
    sell_exchange TEXT NOT NULL,
    buy_price REAL NOT NULL,
    sell_price REAL NOT NULL,
    price_difference_percent REAL NOT NULL,
    trade_amount_eth REAL NOT NULL,
    simulated_profit_usd REAL NOT NULL,  -- Key metric
    gas_cost_usd REAL NOT NULL,
    net_profit_usd REAL NOT NULL
);
```

## How It Works

1. **Price Fetching**: Connects to Polygon RPC and queries:
   - Uniswap V3 Quoter contract for prices
   - QuickSwap Router contract for prices

2. **Opportunity Detection**: 
   - Compares prices between exchanges
   - Calculates percentage price difference
   - Identifies buy-low, sell-high opportunities

3. **Profit Simulation**:
   - Simulates buying 1 ETH worth of tokens on cheaper exchange
   - Simulates selling on more expensive exchange  
   - Subtracts simplified gas cost ($2)
   - Logs if net profit > minimum threshold

4. **Database Logging**: Stores all profitable opportunities with full details

## Token Pairs Monitored

- **WETH/USDC**: Most liquid pair
- **WBTC/USDC**: Popular BTC-denominated pair

## Exchanges Monitored

- **Uniswap V3**: Advanced AMM with concentrated liquidity
- **QuickSwap**: Polygon's native DEX (Uniswap V2 fork)

## Example Output

```
💰 OPPORTUNITY: WETH/USDC | Buy: QuickSwap ($1847.23) | Sell: Uniswap V3 ($1854.67) | Profit: $5.44
💰 OPPORTUNITY: WBTC/USDC | Buy: Uniswap V3 ($43521.15) | Sell: QuickSwap ($43598.73) | Profit: $75.58
```

## File Structure

```
polygon_arbitrage_detector/
├── src/
│   ├── main.rs           # Entry point
│   ├── config.rs         # Configuration management
│   ├── dex.rs           # DEX price fetching logic  
│   ├── detector.rs      # Arbitrage detection logic
│   ├── database.rs      # Database operations
│   └── types.rs         # Data structures
├── config/
│   └── config.toml      # Configuration file
├── Cargo.toml           # Rust dependencies
├── .env.example         # Environment variables template
└── README.md            # This file
```

## Dependencies

- `ethers`: Ethereum/Polygon blockchain interaction
- `sqlx`: Database operations  
- `tokio`: Async runtime
- `serde`: Serialization
- `anyhow`: Error handling

## Troubleshooting

### RPC Issues
- Use Infura or Alchemy for better reliability
- Check RPC URL in .env file

### Database Issues  
- Database file is automatically created
- Check write permissions in project directory

### Price Fetching Errors
- Ensure RPC endpoint is responding
- Check token contract addresses in config

## License

MIT License - see LICENSE file for details.
