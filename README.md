# Stellar Video Poker ♠

Jacks or Better video poker played against a Soroban smart contract on Stellar Testnet.
Deal five cards, keep the ones you like, draw the rest, and get paid by the classic 9/6 pay table.

**Contract (Testnet):** [`CCBJ7P2NDYKISRWFIAT3TW66AMGORMU2FL4DRVHIDWRLQEFQYMXTR4SM`](https://stellar.expert/explorer/testnet/contract/CCBJ7P2NDYKISRWFIAT3TW66AMGORMU2FL4DRVHIDWRLQEFQYMXTR4SM)

**Play it:** https://stellar-video-poker.vercel.app

## How to play

1. Install [Freighter](https://freighter.app), switch it to **Testnet** and fund your account with Friendbot.
2. Open the app and click **Connect Freighter**. Every new player starts with **100 free credits**.
3. Pick a bet from 1 to 5 credits and click **Deal**. The contract shuffles a 52-card deck and deals you five cards.
4. Tap the cards you want to **hold**, then click **Draw**. The contract replaces every card you did not hold with unseen cards from the same deck.
5. The contract scores the final hand and pays `bet × multiplier`:

| Hand            | Pays ×bet                |
| --------------- | ------------------------ |
| Royal Flush     | 250 (**800** at max bet) |
| Straight Flush  | 50                       |
| Four of a Kind  | 25                       |
| Full House      | 9                        |
| Flush           | 6                        |
| Straight        | 4                        |
| Three of a Kind | 3                        |
| Two Pair        | 2                        |
| Jacks or Better | 1                        |

Out of credits? Once a day you can claim a refill back to 100 credits.
Credits are play money stored in the contract; no tokens are wagered.

### Rules enforced by the contract

- Bets must be between 1 and 5 credits and cannot exceed your balance.
- You cannot deal a new hand while one is waiting for a draw.
- A dealt hand must be drawn within **720 ledgers (~1 hour)**. If you walk away, the hand expires and its bet is lost.
- Replacement cards never repeat a card you were dealt.
- Ace counts high or low for straights (`A-2-3-4-5` is a straight; `Q-K-A-2-3` is not).
- The free-credit faucet only works below 100 credits and at most once every 17,280 ledgers (~24 hours).

## How the TTL is used, and why

Soroban charges rent for every ledger entry and expires it when its TTL runs out.
The game puts each piece of data in the storage class that matches **how long it actually needs to live**,
and extends TTL only where that time is worth paying for. Testnet values: a ledger closes every ~5 s,
17,280 ledgers ≈ 1 day, minimum TTL is 720 ledgers (temporary) and 120,960 (persistent),
and the maximum is 3,110,400 ledgers (~180 days).

| Data | Storage | TTL | Why |
| --- | --- | --- | --- |
| Hand in progress | `temporary` | **720 ledgers (~1 h)**, set when dealt | A hand only matters until you draw. An abandoned hand should disappear without anyone paying to keep it or cleaning it up. Temporary storage is the cheapest and is **deleted** by the network on expiry. |
| Faucet cooldown | `temporary` | **17,280 ledgers (~1 day)** | The entry's existence *is* the cooldown. When it expires the player can claim again, with no cleanup transaction needed. |
| Player profile (credits, stats) | `persistent` | bumped to **~179 days** on every play when below 30 days left | Credits must never vanish. Active players keep their own profile alive; each play pays the rent ("active users pay for their own state"). |
| Play history (one entry per hand) | `persistent` | **30 days**, or **~179 days** for hall-of-fame hands (four of a kind or better) | This is the play trace. Ordinary hands are useful for a month, then get archived (still restorable, not lost). Memorable hands earn a longer life. |
| Global stats and table record | `instance` | bumped to **30 days** on every write call when below 7 days left | Small, global data read on most calls. It shares the contract instance's single TTL, so one bump keeps it all warm. |

Two details matter for correctness:

- **TTL is not a security boundary.** Anyone can extend any entry's TTL with an `ExtendFootprintTTLOp`.
  The hand stores its own `expires_ledger` and the contract checks it in `draw`, so extending a hand's TTL
  from outside cannot buy extra time to play it. The faucet stores the claim ledger and checks it the same way.
- **Archived does not mean deleted.** Persistent entries (profile, history) are archived when they expire and
  get restored automatically when a transaction needs them again. Temporary entries (hand, faucet) are
  gone for good, which is exactly what we want for them.

### Tracing every play

Each play leaves two traces:

1. **Storage**: a `PlayRecord` with the cards dealt, which ones were held, the final hand, the rank, bet,
   payout and ledger, keyed by `Play(player, index)`.
2. **Events**: `dealt`, `drawn` and `faucet` events (topics `["poker", <name>, player]`), so the whole history
   can be rebuilt from an indexer even after the storage entries expire.

The frontend shows the last 10 plays from storage, plus a **live TTL inspector** that reads
`liveUntilLedgerSeq` from the RPC for the contract instance, your profile, your hand, the faucet cooldown
and your last 5 plays.

## Contract API

| Function | Description |
| --- | --- |
| `deal(player, bet) -> Hand` | Takes the bet and deals 5 cards. |
| `draw(player, holds: Vec<bool>) -> PlayRecord` | Replaces non-held cards, scores and pays. |
| `claim_credits(player) -> u32` | Daily refill to 100 credits. |
| `get_player`, `get_hand`, `get_play`, `get_history`, `can_claim` | Per-player reads. |
| `global_stats`, `best_play` | Table-wide reads. |

Randomness comes from `env.prng()`, which the host seeds per transaction. It is fine for a play-money game,
but not for real stakes: validators can influence the seed, and a player can call `deal`/`draw` from a
wrapper contract that reverts the whole transaction when the cards are bad, retrying until they win.
That would also let someone fake the `best_play` record. Real value would need commit-reveal or a VRF oracle.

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
```

## Run it locally

Requirements: Rust with the `wasm32v1-none` target, `stellar-cli` 30+, Node 22+ and pnpm.

```bash
# Contract
cargo test
stellar contract build
stellar contract deploy --wasm target/wasm32v1-none/release/video_poker.wasm \
  --source-account <identity> --network testnet

# Frontend
cd frontend
pnpm install
pnpm dev
```

To point the frontend at another deployment, set `VITE_CONTRACT_ID` (and optionally `VITE_RPC_URL`),
or regenerate the bindings:

```bash
stellar contract bindings typescript --network testnet --contract-id <id> --output-dir <dir>
```
