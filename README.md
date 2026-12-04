# Stellar Video Poker ♠

Jacks or Better video poker played against a Soroban smart contract on Stellar Testnet.
Deal five cards, keep the ones you like, draw the rest, and get paid by the classic 9/6 pay table.

**Contract (Testnet):** [`CCBJ7P2NDYKISRWFIAT3TW66AMGORMU2FL4DRVHIDWRLQEFQYMXTR4SM`](https://stellar.expert/explorer/testnet/contract/CCBJ7P2NDYKISRWFIAT3TW66AMGORMU2FL4DRVHIDWRLQEFQYMXTR4SM)

**Play it:** https://stellar-video-poker.vercel.app

## Index

| Doc | What you will find |
| --- | --- |
| [TTL and storage](docs/ttl-and-storage.md) | **The core of the project.** Which storage class each piece of data uses, how long it lives, who pays the rent, and why TTL is never trusted as a security check. |
| [Game rules](docs/game-rules.md) | How to play, the pay table and every rule the contract enforces. |
| [Contract API](docs/contract-api.md) | Public functions, error codes, events, and the limits of on-chain randomness. |
| [Development](docs/development.md) | Project layout, running tests, deploying the contract and running the frontend. |

## TTL in short

Every Soroban entry pays rent and expires when its TTL runs out. The contract puts each piece of data in the
storage class that matches **how long it actually needs to live** (~5 s per ledger, 17,280 ledgers ≈ 1 day):

| Data | Storage | TTL |
| --- | --- | --- |
| Hand in progress | `temporary` | 720 ledgers (~1 h); deleted if abandoned |
| Faucet cooldown | `temporary` | 1 day; the entry existing *is* the cooldown |
| Player profile | `persistent` | bumped to ~179 days on every play |
| Play history | `persistent` | 30 days, ~179 days for four of a kind or better |
| Global stats, best hand | `instance` | bumped to 30 days on every write call |

Key ideas:

- **Temporary storage for throwaway data.** Abandoned hands and faucet cooldowns vanish on their own, with no
  cleanup transaction and the cheapest rent.
- **Active users pay for their own state.** Each play bumps the player's profile only when it is close to expiring.
- **TTL is not a security boundary.** Anyone can extend any entry's TTL, so the hand stores its own
  `expires_ledger` and the contract checks it.
- **Archived is not deleted.** Expired persistent entries are restored when needed; events keep a full trace.

Full explanation, lifecycle diagram and code pointers: [docs/ttl-and-storage.md](docs/ttl-and-storage.md).

## Quick start

```bash
cargo test                      # contract tests
cd frontend && pnpm install && pnpm dev
```

See [Development](docs/development.md) for deployment and configuration.
