# 🌸 Women of Web3 — On-Chain Tribute Wall

> Permanently immortalizing women in crypto on Base Sepolia · Built on IWD 2026

## ✨ Features

- Permanent on-chain tributes, immutable forever
- Rust CLI with beautiful terminal output
- Foundry-tested smart contract
- Deployed on Base Sepolia
- Search tributes by wallet address

## 🛠 Tech Stack

- **Smart Contract:** Solidity + Foundry (forge, cast)
- **CLI:** Rust + alloy-rs + clap
- **Chain:** Base Sepolia (EVM)

## 📋 Prerequisites

- [Rust](https://rustup.rs)
- [Foundry](https://foundry.paradigm.xyz)
- A wallet private key with Base Sepolia ETH
- BaseScan API key (for contract verification)
- Get testnet ETH: [Base Sepolia Faucet](https://www.coinbase.com/faucets/base-ethereum-goerli-faucet)

## 🚀 Quick Start

### 1. Clone

```bash
git clone https://github.com/panditdhamdhere/women-of-web3
cd women-of-web3
```

### 2. Deploy Contract

```bash
cd contracts
cp .env.example .env       # fill in your keys
forge install
forge test                 # all tests must pass
forge script script/Deploy.s.sol --rpc-url base_sepolia --broadcast --verify -vvvv
```

### 3. Copy ABI + Address

```bash
cp out/TributeWall.sol/TributeWall.json ../cli/abi/TributeWall.json
# Copy deployed address into cli/.env as CONTRACT_ADDRESS
```

### 4. Build CLI

```bash
cd ../cli
cp .env.example .env       # fill in your keys
cargo build --release
```

### 5. Add First Tribute

```bash
./target/release/woweb3 add -n "Ada Lovelace" -m "The first programmer. Forever on-chain."
# or: ./target/release/women-of-web3 add ...
```

## ⚙️ Options

- **Disable animations** (e.g. for CI or piping): `NO_ANIMATION=1 woweb3 count`

## 📖 CLI Usage

```bash
# Short: woweb3  |  Full: women-of-web3
woweb3 add -n "Name" -m "Message"              # add tribute (alias: a)
woweb3 ls -l 20 -r                             # list tributes (alias: l)
woweb3 count                                   # total on-chain (alias: c)
woweb3 find -a 0xYourAddress                   # find by wallet (alias: f)
woweb3 info                                    # config & connection (alias: i)
```

## 🧪 Running Tests

```bash
cd contracts && forge test -vvvv
cd cli && cargo test
```

## 🐛 Troubleshooting

| Error | Solution |
|-------|----------|
| `PRIVATE_KEY is not set` | Add `PRIVATE_KEY`, `RPC_URL`, `CONTRACT_ADDRESS` to `cli/.env` |
| `insufficient funds` / `out of gas` | Get testnet ETH from the [Base Sepolia faucet](https://www.coinbase.com/faucets/base-ethereum-goerli-faucet) |
| `connection refused` / `failed to fetch` | Check `RPC_URL` — ensure the endpoint is reachable |
| `invalid CONTRACT_ADDRESS` | Verify the address in `.env` matches your deployed TributeWall |

## 📜 License

MIT
