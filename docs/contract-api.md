# Contract API

Public functions, errors, events and the randomness model of the `video-poker` contract.

## Functions

| Function | Description |
| --- | --- |
| `deal(player, bet) -> Hand` | Takes the bet and deals 5 cards. |
| `draw(player, holds: Vec<bool>) -> PlayRecord` | Replaces non-held cards, scores and pays. |
| `claim_credits(player) -> u32` | Daily refill to 100 credits. |
| `get_player`, `get_hand`, `get_play`, `get_history`, `can_claim` | Per-player reads. |
| `global_stats`, `best_play` | Table-wide reads. |

`deal`, `draw` and `claim_credits` require the player's authorization and bump the instance TTL.

## Errors

| Code | Error | When |
| --- | --- | --- |
| 1 | `InvalidBet` | Bet is not between 1 and 5. |
| 2 | `InsufficientCredits` | Bet is higher than the balance. |
| 3 | `HandInProgress` | A hand is still waiting for a draw. |
| 4 | `NoActiveHand` | No hand to draw, or it expired. |
| 5 | `InvalidHolds` | `holds` does not contain exactly five flags. |
| 6 | `FaucetCooldown` | Credits were already claimed in the last 24 hours. |
| 7 | `FaucetNotNeeded` | Balance is already at or above the starting 100 credits, or the player has never played. |

## Events

| Topics | Data |
| --- | --- |
| `["poker", "dealt", player]` | `bet`, `cards`, `expires_ledger` |
| `["poker", "drawn", player]` | `index`, `held`, `final_hand`, `rank`, `payout` |
| `["poker", "faucet", player]` | `credits` |

Events let an indexer rebuild the full play history even after storage entries expire.
See [TTL and storage](ttl-and-storage.md#tracing-every-play).

## Randomness

Randomness comes from `env.prng()`, which the host seeds per transaction. It is fine for a play-money game,
but not for real stakes: validators can influence the seed, and a player can call `deal`/`draw` from a
wrapper contract that reverts the whole transaction when the cards are bad, retrying until they win.
That would also let someone fake the `best_play` record. Real value would need commit-reveal or a VRF oracle.
