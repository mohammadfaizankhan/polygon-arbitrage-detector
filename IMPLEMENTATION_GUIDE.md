# Polygon Arbitrage Detector – Implementation Guide

---

## 📋 Prerequisites

1. **Install Rust**: [https://rustup.rs/](https://rustup.rs/)  
2. **Install Git** (if not already installed)  
3. **(Optional)** Obtain a Polygon RPC URL – a public one is provided by default.

---

## 🚀 Step 1: Project Setup

```bash
# Extract the provided zip file
unzip polygon_arbitrage_detector.zip
cd polygon_arbitrage_detector

# Copy environment template
cp .env.example .env
```

---

## 🗄️ Database Setup *(REQUIRED)*

> ⚠️ **Important**: The application **requires** the file `data/arbitrage_opportunities.db` to exist **before** it runs. The schema is auto-created on first run, but the file must be present.

```bash
# Create the data directory if it doesn't exist
mkdir -p data

# Create the database file
touch data/arbitrage_opportunities.db

# Optional: Initialize with SQLite (ensures it's a valid SQLite file)
sqlite3 data/arbitrage_opportunities.db "VACUUM;"
```

---

## ⚙️ Step 2: Configuration

### Environment Variables (`.env`)

Edit `.env` (optional):

```env
# Use public RPC (default) or your own
POLYGON_RPC_URL=https://polygon-rpc.com

# Database location (relative to project root)
DATABASE_URL=sqlite:data/arbitrage_opportunities.db
```

> ✅ **Note**: Ensure the path in `DATABASE_URL` matches the actual location (`data/` prefix is required).

### Application Config (`config/config.toml`)

```toml
# Scan frequency
scan_interval_seconds = 30

# Profitability settings
minimum_profit_threshold_usd = 5.0
fixed_trade_amount_eth = 1.0
gas_cost_simulation_usd = 2.0

# Token definitions
[tokens]
weth = "0x7ceB23fD6bC0adD59E62ac25578270cFf1b9f619"
usdc = "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174"
# Add more tokens as needed
```

---

## 📦 Step 3: Install Dependencies

```bash
cargo build
```

This will:
- Download all Rust dependencies
- Compile the project
- Verify your setup

---

## ▶️ Step 4: Run the Bot

```bash
cargo run
```

The bot will:
- Connect to Polygon via RPC
- Fetch prices from QuickSwap and Uniswap V3
- Scan for arbitrage every `scan_interval_seconds`
- Log profitable opportunities to console and database

---

## 🔍 Step 5: Monitor Results

### Console Output Example

```
💰 OPPORTUNITY: WETH/USDC | Buy: QuickSwap ($1847.23) | Sell: Uniswap V3 ($1854.67) | Profit: $5.44
```

### Query the Database

First, ensure `sqlite3` is installed:

```bash
# Ubuntu/Debian
sudo apt install sqlite3

# macOS
brew install sqlite3
```

Then query:

```bash
# View last 10 opportunities
sqlite3 data/arbitrage_opportunities.db \
  "SELECT * FROM arbitrage_opportunities ORDER BY timestamp DESC LIMIT 10;"

# View top 5 profitable opportunities
sqlite3 data/arbitrage_opportunities.db \
  "SELECT base_token, quote_token, buy_exchange, sell_exchange, net_profit_usd 
   FROM arbitrage_opportunities 
   WHERE net_profit_usd > 0 
   ORDER BY net_profit_usd DESC LIMIT 5;"
```

---

## 🧩 How Each File Works

| File               | Purpose |
|--------------------|--------|
| `src/main.rs`      | Application entry point; sets up logging, config, DB, and main loop |
| `src/config.rs`    | Loads and validates config from `config.toml` and `.env` |
| `src/dex.rs`       | Connects to Polygon RPC; fetches prices from Uniswap V3 & QuickSwap using contract ABIs |
| `src/detector.rs`  | Compares prices, calculates arbitrage profit (after simulated gas) |
| `src/database.rs`  | Manages SQLite DB creation and insertion of opportunities |
| `src/types.rs`     | Defines core data structures: `ArbitrageOpportunity`, `TokenPair`, etc. |

---

## 💡 Understanding the Output

Example log:
```
💰 OPPORTUNITY: WETH/USDC | Buy: QuickSwap ($1847.23) | Sell: Uniswap V3 ($1854.67) | Profit: $5.44
```

Interpretation:
- **Action**: Buy WETH with USDC on **QuickSwap** at $1847.23/ETH
- **Action**: Sell WETH for USDC on **Uniswap V3** at $1854.67/ETH
- **Gross profit**: $7.44
- **Net profit**: $5.44 (after $2 simulated gas cost)

---

## 🗃️ Database Schema

Table: `arbitrage_opportunities`

| Column                   | Description |
|--------------------------|-------------|
| `timestamp`              | Time opportunity was detected (UTC) |
| `base_token`             | Token being traded (e.g., `WETH`) |
| `quote_token`            | Quote currency (e.g., `USDC`) |
| `buy_exchange`           | Exchange with lower price (buy here) |
| `sell_exchange`          | Exchange with higher price (sell here) |
| `buy_price`              | Price on buy exchange (in quote token) |
| `sell_price`             | Price on sell exchange |
| `price_difference_percent` | % difference between prices |
| `trade_amount_eth`       | Fixed amount used in simulation (e.g., 1.0 ETH) |
| `simulated_profit_usd`   | Gross profit in USD |
| `gas_cost_usd`           | Simulated gas cost ($2 by default) |
| `net_profit_usd`         | Final profit after gas |

---

## 🛠️ Customization Options

### Add New Token Pairs
Edit `config/config.toml`:
```toml
[tokens]
wbtc = "0x1BFD67037B42Cf73acF2047067bd4F2C47D9BfD6"
dai  = "0x8f3Cf7ad23Cd3CaDbD9735AFf958023239c6A063"
```

> 🔁 The bot currently supports **WETH/USDC** by default. To support other pairs, you may need to extend `detector.rs`.

### Adjust Scan Frequency
```toml
scan_interval_seconds = 10  # Faster scanning (use cautiously)
```

### Lower Profit Threshold
```toml
minimum_profit_threshold_usd = 1.0  # Capture smaller opportunities
```

### Use a Private RPC (Recommended for Production)
In `.env`:
```env
POLYGON_RPC_URL=https://polygon-mainnet.g.alchemy.com/v2/YOUR_API_KEY
```

---

## 🛑 Troubleshooting

| Issue | Solution |
|------|---------|
| **Build fails** | Run `rustup update`, then `cargo clean && cargo build` |
| **RPC errors** | Check internet; try a different RPC (e.g., Alchemy, Infura) |
| **Database not found** | Ensure `data/arbitrage_opportunities.db` exists and is writable |
| **No opportunities logged** | Lower `minimum_profit_threshold_usd`; verify RPC returns data |
| **Permission denied** | Ensure you have write access to the `data/` directory |

---

## 🏭 Production Considerations

1. **Use a reliable RPC provider** (e.g., Alchemy, Infura) instead of public endpoints.
2. The bot includes **robust error handling** – it won’t crash on transient network issues.
3. All activity is **logged to console and persisted in SQLite**.
4. Written in **Rust** for high performance and memory safety.

---
