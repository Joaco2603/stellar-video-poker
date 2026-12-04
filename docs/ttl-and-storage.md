# TTL and storage strategy

How the contract decides where each piece of data lives and how long it stays alive.

## Contents

1. [Soroban rent in one minute](#soroban-rent-in-one-minute)
2. [The policy at a glance](#the-policy-at-a-glance)
3. [Entry by entry](#entry-by-entry)
4. [Correctness rules](#correctness-rules)
5. [Lifecycle of one hand](#lifecycle-of-one-hand)
6. [Tracing every play](#tracing-every-play)
7. [Live TTL inspector](#live-ttl-inspector)
8. [Where it lives in the code](#where-it-lives-in-the-code)

## Soroban rent in one minute

Every ledger entry on Soroban pays rent and has a **TTL** (time to live, counted in ledgers).
When the TTL runs out, what happens depends on the storage class:

| Storage | On expiry | Cost | Good for |
| --- | --- | --- | --- |
| `temporary` | **Deleted** for good | Cheapest | Short-lived data that can disappear |
| `persistent` | **Archived**, restorable later | More expensive | Data that must never be lost |
| `instance` | Archived together with the contract instance | Shares one TTL | Small global data read on most calls |

Testnet numbers used below: a ledger closes every ~5 s, so **17,280 ledgers ≈ 1 day**.
The minimum TTL is 720 ledgers for temporary entries and 120,960 for persistent ones;
the maximum is 3,110,400 ledgers (~180 days).

## The policy at a glance

The rule is simple: **put each piece of data in the storage class that matches how long it actually needs
to live, and only pay to extend TTL where that time is worth it.**

| Data | Storage | TTL | Why |
| --- | --- | --- | --- |
| Hand in progress | `temporary` | **720 ledgers (~1 h)**, set when dealt | Only matters until you draw. Abandoned hands disappear with no cleanup cost. |
| Faucet cooldown | `temporary` | **17,280 ledgers (~1 day)** | The entry existing *is* the cooldown. |
| Player profile (credits, stats) | `persistent` | bumped to **~179 days** on every play when below 30 days left | Credits must never vanish; active players pay their own rent. |
| Play history (one entry per hand) | `persistent` | **30 days**, or **~179 days** for hall-of-fame hands | Ordinary hands matter for a month; memorable ones earn a longer life. |
| Global stats and table record | `instance` | bumped to **30 days** on every write call when below 7 days left | Read on most calls; one bump keeps it all warm. |

## Entry by entry

### Hand in progress — `temporary`, 720 ledgers

A dealt hand is only useful until the player draws. If they walk away, nobody should pay to keep it
around or send a transaction to clean it up. Temporary storage is the cheapest option and the network
deletes the entry on expiry. 720 ledgers is the network minimum, which also happens to be a sensible
"you have one hour to finish the hand" limit. When the hand is drawn, the entry is removed immediately.

### Faucet cooldown — `temporary`, 17,280 ledgers

The faucet refills a player to 100 credits at most once per day. Instead of storing a timestamp forever,
the contract writes a temporary entry with a one-day TTL. While the entry exists, the faucet is cooling
down; once the network deletes it, the player can claim again. No cleanup transaction, no permanent cost.

### Player profile — `persistent`, bumped to ~179 days

Credits and stats must never disappear, so they live in persistent storage. Every play rewrites the
profile and calls `extend_ttl(threshold = 30 days, extend_to = 179 days)`. The threshold means the bump
only costs something when fewer than 30 days remain, so frequent players do not pay for a bump on every
hand. In short: **active users pay for their own state**. Inactive profiles get archived, not lost.

### Play history — `persistent`, 30 or ~179 days

Each finished hand writes a `PlayRecord`. Ordinary hands live for 30 days, then get archived
(still restorable). Hands of **four of a kind or better** are hall-of-fame plays and live ~179 days.
The TTL is set once on write; records are never bumped again.

### Global stats and best play — `instance`, bumped to 30 days

Table-wide counters and the best hand ever played are small and read on most calls. Instance storage
shares the contract instance's single TTL, so `deal`, `draw` and `claim_credits` each call
`extend_ttl(threshold = 7 days, extend_to = 30 days)` and keep everything warm with one bump.
Read-only getters do not bump.

## Correctness rules

### TTL is not a security boundary

Anyone can extend any entry's TTL with an `ExtendFootprintTTLOp`. If the contract relied on TTL expiry
alone, a player could keep a bad-looking deadline alive from outside and play the hand later.

So the hand stores its own `expires_ledger` (`dealt_ledger + HAND_TTL - 1`), and `draw` rejects the hand
with `NoActiveHand` once the current ledger is past it, even if the entry still exists.
The faucet does the same: it stores the claim ledger and checks `sequence < claimed + FAUCET_COOLDOWN`.

### Archived does not mean deleted

Persistent entries (profile, history) are archived when they expire and are restored automatically
when a transaction needs them again. Temporary entries (hand, faucet) are gone for good, which is exactly
what we want for them.

## Lifecycle of one hand

```
deal(player, bet)
  ├─ instance       bump to 30 d (if < 7 d left)
  ├─ Hand(player)   temporary, TTL 720, expires_ledger = now + 719
  └─ event          ["poker", "dealt", player]

draw(player, holds)        ← must happen while ledger <= expires_ledger
  ├─ instance       bump to 30 d (if < 7 d left)
  ├─ Hand(player)   removed
  ├─ Player(player) persistent, bump to 179 d (if < 30 d left)
  ├─ Play(player,i) persistent, TTL 30 d (179 d if four of a kind or better)
  └─ event          ["poker", "drawn", player]

no draw within 720 ledgers
  └─ Hand(player)   deleted by the network, bet is lost
```

## Tracing every play

Each play leaves two traces:

1. **Storage**: a `PlayRecord` with the cards dealt, which ones were held, the final hand, the rank,
   bet, payout and ledger, keyed by `Play(player, index)`.
2. **Events**: `dealt`, `drawn` and `faucet` events (topics `["poker", <name>, player]`), so the whole
   history can be rebuilt from an indexer even after the storage entries expire.

## Live TTL inspector

The frontend reads `liveUntilLedgerSeq` from the RPC (`getLedgerEntries`) for the contract instance,
your profile, your hand, the faucet cooldown and your last 5 plays, and shows how many ledgers each one
has left. An entry that does not exist (or already expired) shows as missing.

## Where it lives in the code

| What | File |
| --- | --- |
| TTL constants, storage keys, bump helpers | [`contracts/video-poker/src/storage.rs`](../contracts/video-poker/src/storage.rs) |
| Where bumps and `expires_ledger` checks happen | [`contracts/video-poker/src/lib.rs`](../contracts/video-poker/src/lib.rs) |
| Events | [`contracts/video-poker/src/events.rs`](../contracts/video-poker/src/events.rs) |
| TTL reader (RPC) | [`frontend/src/lib/ttl.ts`](../frontend/src/lib/ttl.ts) |
| TTL panel UI | [`frontend/src/components/TtlPanel.tsx`](../frontend/src/components/TtlPanel.tsx) |
