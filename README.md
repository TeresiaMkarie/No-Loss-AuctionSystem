# ⚡ No-Loss AuctionSystem— 

> A decentralised auction system built on Stellar using Soroban smart contracts (Rust).  
> Every outbid bidder is **automatically refunded on-chain**. No funds are ever lost.

---

## 🔗 Deployed Contract

| Item | Value |
|------|-------|
| **Network** | Stellar Testnet |
| **Contract ID** | `CC4LWAYW5RVBBGX6HUJQNX2JY7RDCUPJZHCJRB7XDWGER6YFQUNN7CQS` |
| **Explorer** | [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CC4LWAYW5RVBBGX6HUJQNX2JY7RDCUPJZHCJRB7XDWGER6YFQUNN7CQS) |
| **Deployed** | 2026-05-30 |

---

## 📌 Project Overview

The No-Loss Auction Protocol is a decentralised bidding system where:

- Bids are placed using any **SEP-41 compatible token**
- The **previous highest bidder is refunded automatically** when outbid
- The **seller receives funds** only when the auction is finalised after the deadline
- The auction can only be **cancelled if no bids exist**
- All logic is enforced **on-chain** with no trusted intermediary

---

## 🏗 Architecture

```
auction_system/
├── contracts/
│   └── auction-system/
│       ├── src/
│       │   └── lib.rs          # Soroban smart contract (Rust)
│       ├── Cargo.toml          # Rust dependencies
│       └── deploy.sh           # Build & deploy script
├── frontend/
│   ├── src/          
│   └── index.html         # Full dApp UI
└── README.md
```

---

## ✅ Smart Contract Features

| Function | Description |
|----------|-------------|
| `initialize` | One-time setup, records admin address |
| `create_auction` | Create auction with SEP-41 token, reserve price and deadline |
| `place_bid` | Place a bid — previous highest bidder is auto-refunded |
| `finalize_auction` | After deadline, transfer winning bid to seller |
| `cancel_auction` | Cancel only if no bids exist — seller only |
| `get_auction` | Read full auction state |
| `get_highest_bid` | Read current highest bid amount |
| `get_highest_bidder` | Read current highest bidder address |
| `get_time_remaining` | Seconds remaining until deadline |

---

## 🛡 Security Model

- **No-loss guarantee** — refund happens atomically in the same transaction as the new bid. If the refund fails, the entire `place_bid` call is reverted.
- **Deadline enforced on-chain** — bids after deadline are rejected by ledger timestamp.
- **Cancel guard** — `cancel_auction` reverts if any bid has been placed, protecting bidders.
- **Auth on all mutations** — every state-changing function requires `require_auth()` from the relevant party.

---

##Quick Start

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32v1-none

# Install Stellar CLI
cargo install --locked stellar-cli --features opt
```

### Build the Contract

```bash
cd contracts/auction-system
stellar contract build
```

### Deploy to Testnet

```bash
stellar keys generate deployer --network testnet
stellar keys fund deployer --network testnet

stellar contract deploy \
  --wasm ~/Documents/auction_system/target/wasm32v1-none/release/auction_system.wasm \
  --source deployer \
  --network testnet
```

### Initialize the Contract

```bash
stellar contract invoke \
  --id CC4LWAYW5RVBBGX6HUJQNX2JY7RDCUPJZHCJRB7XDWGER6YFQUNN7CQS \
  --source deployer \
  --network testnet \
  -- initialize \
  --admin $(stellar keys address deployer)
```

### Run the Frontend

```bash
# Open frontend/index.html with Live Server in VS Code
# Or drag the frontend folder to netlify.com for a public URL
```

---

## Frontend Features

- Live countdown timer to auction deadline
- Place bid panel with auto-refund notice
- Bid history with leading indicator
- Admin panel with tabs for Create / Cancel / Initialize
- Freighter wallet connect button
- Toast notifications for all actions
- Connected to Stellar Testnet via Soroban RPC

---

##  Running Tests

```bash
cd contracts/auction-system
cargo test --features testutils
```

Tests cover:
- Full auction lifecycle (create → bid → outbid with refund → finalize)
- Cancel with bids (must fail)
- Cancel without bids (must succeed)
- Bid below reserve price (must fail)

---

## 🌐 Resources

- [Stellar Soroban Docs](https://developers.stellar.org/docs/build/smart-contracts/overview)
- [SEP-41 Token Standard](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)
- [Freighter Wallet](https://freighter.app)
- [Stellar Expert Explorer](https://stellar.expert/explorer/testnet)

---

## Author

Built by **TeresiaMkarie as part of the Stellar BootCamp 
GitHub: [TeresiaMkarie/No-Loss-AuctionSystem](https://github.com/TeresiaMkarie/No-Loss-AuctionSystem)