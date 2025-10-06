# Implementation Guide - Step by Step

## Prerequisites
1. Install Rust: https://rustup.rs/
2. Ensure you have Git installed
3. Get a Polygon RPC URL (optional - default public RPC provided)

## Step 1: Project Setup
```bash
# Extract the provided zip file
unzip polygon_arbitrage_detector.zip
cd polygon_arbitrage_detector

# Copy environment template
cp .env.example .env
```

## Step 2: Configuration
Edit `.env` file (optional):
```bash
# Use public RPC (default) or your own
POLYGON_RPC_URL=https://polygon-rpc.com

# Database location
DATABASE_URL=sqlite:arbitrage_opportunities.db
```

Edit `config/config.toml`:
```toml
# Adjust these values based on your needs:
scan_interval_seconds = 30              # How often to check (seconds)
minimum_profit_threshold_usd = 5.0      # Minimum profit to log ($)
fixed_trade_amount_eth = 1.0            # Trade simulation amount (ETH)
gas_cost_simulation_usd = 2.0           # Simplified gas cost ($)
```

## Step 3: Dependencies Installation
```bash
# This will download and compile all dependencies
cargo build
```

## Step 4: Run the Bot
```bash
# Start the detector
cargo run
```

## Step 5: Monitor Results

### Console Output
You'll see real-time logs like:
```
💰 OPPORTUNITY: WETH/USDC | Buy: QuickSwap ($1847.23) | Sell: Uniswap V3 ($1854.67) | Profit: $5.44
```

### Database Query
```bash
# Install SQLite command line tool
sudo apt install sqlite3  # Ubuntu/Debian
brew install sqlite3      # macOS

# View opportunities
sqlite3 arbitrage_opportunities.db "SELECT * FROM arbitrage_opportunities ORDER BY timestamp DESC LIMIT 10;"

# View only profitable ones
sqlite3 arbitrage_opportunities.db "SELECT base_token, quote_token, buy_exchange, sell_exchange, net_profit_usd FROM arbitrage_opportunities WHERE net_profit_usd > 0 ORDER BY net_profit_usd DESC LIMIT 5;"
```

## How Each File Works

### src/main.rs
- Entry point of the application
- Sets up logging, configuration, database
- Runs the main detection loop every 30 seconds

### src/config.rs  
- Loads configuration from TOML file
- Handles environment variable overrides
- Validates settings

### src/dex.rs
- Connects to Polygon RPC
- Fetches prices from Uniswap V3 and QuickSwap
- Uses smart contract ABIs to call DEX functions

### src/detector.rs
- Compares prices between exchanges
- Calculates arbitrage opportunities  
- Simulates profit after gas costs

### src/database.rs
- Creates SQLite database and table
- Logs all profitable opportunities
- Provides query functions

### src/types.rs
- Defines data structures used throughout the app
- ArbitrageOpportunity, TokenPair, PriceQuote

## Understanding the Output

When the bot finds an opportunity, it logs:

```
💰 OPPORTUNITY: WETH/USDC | Buy: QuickSwap ($1847.23) | Sell: Uniswap V3 ($1854.67) | Profit: $5.44
```

This means:
- Token pair: WETH/USDC  
- Buy 1 ETH worth of WETH on QuickSwap for $1847.23
- Sell it on Uniswap V3 for $1854.67
- Gross profit: $7.44
- After $2 gas cost: $5.44 net profit

## Database Schema Explanation

```sql
arbitrage_opportunities (
    timestamp             -- When opportunity was found
    base_token           -- Token being traded (WETH, WBTC)
    quote_token          -- Quote currency (USDC)
    buy_exchange         -- Where to buy (cheaper)
    sell_exchange        -- Where to sell (more expensive)  
    buy_price           -- Price on buy exchange
    sell_price          -- Price on sell exchange
    price_difference_percent -- % difference between exchanges
    trade_amount_eth    -- Always 1.0 (fixed simulation)
    simulated_profit_usd -- Gross profit before gas
    gas_cost_usd        -- Simulated gas cost ($2)
    net_profit_usd      -- Final profit after gas
)
```

## Customization Options

### Change Token Pairs
Edit `config/config.toml`:
```toml
[tokens]
weth = "0x7ceB23fD6bC0adD59E62ac25578270cFf1b9f619"
usdc = "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174"  
# Add more tokens here
```

### Adjust Scan Frequency
```toml
scan_interval_seconds = 10  # Check every 10 seconds (faster)
```

### Change Profit Threshold
```toml
minimum_profit_threshold_usd = 1.0  # Log opportunities > $1
```

### Use Different RPC
```bash
# In .env file
POLYGON_RPC_URL=https://polygon-mainnet.g.alchemy.com/v2/YOUR_API_KEY
```

## Troubleshooting

### Build Errors
```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build
```

### RPC Errors
- Check internet connection
- Try different RPC endpoint
- Verify Polygon network is operational

### Database Errors  
- Ensure write permissions in project directory
- Check if SQLite is properly installed

### No Opportunities Found
- Market may not have significant price differences
- Lower the `minimum_profit_threshold_usd`
- Check if RPC is returning valid data

## Production Considerations

1. **RPC Reliability**: Use paid RPC service (Infura/Alchemy)
2. **Error Handling**: Bot continues running despite individual errors
3. **Logging**: All activities logged to console and database
4. **Performance**: Rust provides excellent performance for this use case

## Next Steps

1. Run the bot and collect data
2. Analyze the database to understand market patterns
3. Adjust parameters based on findings
4. Consider adding more token pairs or exchanges
