# NEAR Token

A simple fungible token smart contract built on the NEAR Protocol using Rust and the `near-sdk`.

This project demonstrates a basic token implementation with mint, burn, transfer, and pause functionality.

## Features

* Mint new tokens (owner only)
* Burn tokens
* Transfer tokens between accounts
* Pause / Unpause the contract
* Check balances
* View token metadata (name, symbol, decimals)

## Contract Details

| Field          | Value                                          |
| -------------- | ---------------------------------------------- |
| Language       | Rust                                           |
| Framework      | near-sdk                                       |
| Token Standard | Custom (NEP-141 compatible design recommended) |
| Decimals       | 9                                              |

## Project Structure

```
near-token/
├── Cargo.toml
├── src
│   └── lib.rs
├── target
└── README.md
```

## Prerequisites

Install the following tools:

* Rust
* NEAR CLI
* WASM target

Install Rust target:

```
rustup target add wasm32-unknown-unknown
```
Check rust version

```
rustc --version -> rustc 1.86.0
```

## Build Contract

```
cargo near build non-reproducible-wasm
```

## Deploy Contract

```
near contract deploy \
  contract.testnet \
  use-file target/near/token_near.wasm \
  without-init-call \
  network-config testnet \
  sign-with-keychain \
  send
```
## Contract Call
```
near contract call-function as-transaction \
  near.token.testnet \
  new \
  json-args '{"name": "near Token", "symbol": "near"}' \
  prepaid-gas '30 Tgas' \
  attached-deposit '0 NEAR' \
  sign-as token.testnet \
  network-config testnet \
  sign-with-keychain \
  send
```

Check token name:

```
near contract call-function as-read-only near.token.testnet name json-args '{}' network-config testnet now
```

Mint tokens:

```
near contract call-function as-transaction \
  near.token.testnet \
  mint \
  json-args '{"to": "token.testnet", "value": "1000000000000"}' \
  prepaid-gas '30 Tgas' \
  attached-deposit '0 NEAR' \
  sign-as token.testnet \
  network-config testnet \
  sign-with-keychain \
  send
  
```
Check Balance:
```
near contract call-function as-read-only \
  near.token.testnet \
  balance_of \
  json-args '{"account_id": "token.testnet"}' \
  network-config testnet \
  now
```

