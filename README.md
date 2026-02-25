# Anchor Vault

A SOL vault program built with the Anchor framework. Completed as part of the [Blueshift](https://blueshift.gg/) course challenge.

## Features

- **Deposit**: Transfer SOL into a user-specific PDA vault
- **Withdraw**: Withdraw all SOL from vault back to the owner (PDA-signed CPI)

## Key Concepts

- PDA derivation with `[b"vault", user_pubkey]` seeds
- CPI to System Program for SOL transfers
- `CpiContext::new_with_signer` for PDA-authorized withdrawals

## Status

✅ Challenge passed

## Note

This project was completed with significant AI assistance as part of my learning.