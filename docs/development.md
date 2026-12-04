# Development

Project layout, local setup and deployment.

## Project layout

```
contracts/video-poker/   Soroban contract (Rust)
  src/cards.rs           card encoding, hand evaluator, pay table
  src/storage.rs         storage keys, data types and TTL policy
  src/events.rs          contract events
  src/lib.rs             game entry points
  src/test*.rs           unit and integration tests
frontend/                Vite + React + TypeScript app
  src/contracts/         generated TypeScript bindings
  src/lib/               wallet, contract service, TTL reader
  src/hooks/, components/
docs/                    project documentation
```

## Requirements

Rust with the `wasm32v1-none` target, `stellar-cli` 30+, Node 22+ and pnpm.

## Contract

```bash
cargo test
stellar contract build
stellar contract deploy --wasm target/wasm32v1-none/release/video_poker.wasm \
  --source-account <identity> --network testnet
```

The `contracts/video-poker/Makefile` wraps the same steps: `make build`, `make test`, `make fmt`.

## Frontend

```bash
cd frontend
pnpm install
pnpm dev
```

To point the frontend at another deployment, set `VITE_CONTRACT_ID` (and optionally `VITE_RPC_URL`),
or regenerate the bindings:

```bash
stellar contract bindings typescript --network testnet --contract-id <id> --output-dir <dir>
```
