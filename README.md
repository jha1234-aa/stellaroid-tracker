# Stellaroid Earn

On-chain credential verification with instant XLM rewards and direct employer payments.

Stellaroid Earn enables schools, bootcamps, and organizations to issue verifiable certificates on Stellar. Students receive instant XLM rewards, and employers can verify credentials and pay verified wallets directly.

---

# Problem

Graduating students in Southeast Asia cannot easily prove credentials to employers.  
Manual verification through email, PDFs, or school contacts delays hiring and limits access to immediate income opportunities.

This results in:
- Slow hiring process  
- Lost freelance opportunities  
- Fraudulent certificates  
- No financial incentive for completing programs  

---

# Solution

Stellaroid Earn registers certificates on-chain using Soroban smart contracts.  
Each certificate is tied to:

- Unique certificate hash  
- Student wallet address  
- Verification status  
- Reward eligibility  

When a certificate is issued:
- Student receives XLM reward  
- Employers instantly verify credentials  
- Employers send payments directly to verified wallets  

All transactions occur on Stellar for fast and low-cost execution.

---

# MVP Flow (Demo in under 2 minutes)

1. University registers certificate  
2. Contract stores hash + owner wallet  
3. Student receives XLM reward  
4. Employer verifies certificate  
5. Employer sends payment  
6. Student receives funds instantly  

---

# Timeline

Day 1 — Smart Contract  
Day 2 — Tests  
Day 3 — Frontend verify UI  
Day 4 — Wallet integration  
Day 5 — Demo  

---

# Stellar Features Used

- Soroban Smart Contract  
- XLM Transfers  
- Custom Tokens (optional)  
- Trustlines  

---

# Vision

Stellaroid Earn creates a learn-to-earn credential economy where:

- Students earn XLM for completing programs  
- Certificates unlock financial opportunities  
- Employers hire faster with on-chain proof  
- Schools issue tamper-proof credentials  
- DAOs fund verified talent  

---

# Prerequisites

Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Restart terminal then verify:

```bash
rustc --version
cargo --version
```

Install Soroban CLI

```bash
cargo install --locked soroban-cli
```

Verify installation

```bash
soroban --version
```

Add wasm target

```bash
rustup target add wasm32-unknown-unknown
```

---

# Build

```bash
soroban contract build
```

Output:

```
target/wasm32-unknown-unknown/release/stellaroid_earn.wasm
```

---

# Test

```bash
cargo test
```

---

# Deploy to Testnet

Generate identity

```bash
soroban config identity generate alice
```

Fund account

```bash
soroban config identity fund alice --network testnet
```

Deploy contract

```bash
soroban contract deploy \
--wasm target/wasm32-unknown-unknown/release/stellaroid_earn.wasm \
--source alice \
--network testnet
```

---

# Example Contract Calls

## Register Certificate

```bash
soroban contract invoke \
--id CONTRACT_ID \
--source alice \
--network testnet \
-- register_certificate \
--owner STUDENT_ADDRESS \
--hash 0x1111111111111111111111111111111111111111111111111111111111111111
```

---

## Verify Certificate

```bash
soroban contract invoke \
--id CONTRACT_ID \
--source alice \
--network testnet \
-- verify_certificate \
--hash 0x1111111111111111111111111111111111111111111111111111111111111111
```

---

## Reward Student

```bash
soroban contract invoke \
--id CONTRACT_ID \
--source alice \
--network testnet \
-- reward_student \
--hash HASH \
--token TOKEN_ADDRESS \
--amount 1000000
```

---

## Employer Payment

```bash
soroban contract invoke \
--id CONTRACT_ID \
--source employer \
--network testnet \
-- link_payment \
--employer EMPLOYER_ADDRESS \
--hash HASH \
--token TOKEN_ADDRESS \
--amount 5000000
```

---

# Project Structure

```
stellaroid-earn/
│
├── Cargo.toml
├── README.md
└── src/
    ├── lib.rs
    └── test.rs
```

---
https://stellar.expert/explorer/testnet/tx/fcbe02235ddf1307982dd3141e15cf8e57b59c47ec72dcdde5e8b6529e78a8ca

# License


MIT License

Copyright (c) 2026 Stellaroid

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files.