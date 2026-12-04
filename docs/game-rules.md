# Game rules

Jacks or Better video poker with the classic 9/6 pay table, enforced by the contract.

## How to play

1. Install [Freighter](https://freighter.app), switch it to **Testnet** and fund your account with Friendbot.
2. Open the app and click **Connect Freighter**. Every new player starts with **100 free credits**.
3. Pick a bet from 1 to 5 credits and click **Deal**. The contract shuffles a 52-card deck and deals you five cards.
4. Tap the cards you want to **hold**, then click **Draw**. The contract replaces every card you did not hold
   with unseen cards from the same deck.
5. The contract scores the final hand and pays `bet × multiplier`.

## Pay table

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

## Rules enforced by the contract

- Bets must be between 1 and 5 credits and cannot exceed your balance.
- You cannot deal a new hand while one is waiting for a draw.
- A dealt hand must be drawn within **720 ledgers (~1 hour)**. If you walk away, the hand expires and its bet
  is lost. See [TTL and storage](ttl-and-storage.md#hand-in-progress--temporary-720-ledgers).
- Replacement cards never repeat a card you were dealt.
- Ace counts high or low for straights (`A-2-3-4-5` is a straight; `Q-K-A-2-3` is not).
- The free-credit faucet only works below 100 credits and at most once every 17,280 ledgers (~24 hours).
