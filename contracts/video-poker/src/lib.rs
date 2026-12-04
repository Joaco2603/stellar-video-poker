//! Video Poker (Jacks or Better) on Soroban.
//!
//! Deal five cards, choose which ones to hold, draw replacements and get paid
//! according to the classic 9/6 pay table. Credits are play money that live in
//! the contract; nothing of value is wagered.

#![no_std]

mod cards;
mod errors;
mod events;
mod storage;

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

pub use cards::HandRank;
pub use errors::Error;
pub use storage::{BestPlay, GlobalStats, Hand, PlayRecord, PlayerStats};

use cards::{evaluate, payout_multiplier, DECK_SIZE, HAND_SIZE};
use events::{CreditsClaimed, Dealt, Drawn};
use storage::HAND_TTL;

pub const STARTING_CREDITS: u32 = 100;
pub const MAX_BET: u32 = 5;
pub const MAX_HISTORY_PAGE: u32 = 10;

#[contract]
pub struct VideoPoker;

#[contractimpl]
impl VideoPoker {
    /// Takes the bet from the player's credits and deals five fresh cards.
    /// New players start with `STARTING_CREDITS`.
    pub fn deal(env: Env, player: Address, bet: u32) -> Result<Hand, Error> {
        player.require_auth();
        storage::bump_instance(&env);

        if bet == 0 || bet > MAX_BET {
            return Err(Error::InvalidBet);
        }
        if active_hand(&env, &player).is_some() {
            return Err(Error::HandInProgress);
        }

        let mut global = storage::read_global(&env);
        let mut stats = match storage::read_player(&env, &player) {
            Some(stats) => stats,
            None => {
                global.players += 1;
                new_player()
            }
        };
        if stats.credits < bet {
            return Err(Error::InsufficientCredits);
        }

        let mut deck = full_deck(&env);
        env.prng().shuffle(&mut deck);
        let cards = deck.slice(0..HAND_SIZE);

        let now = env.ledger().sequence();
        let hand = Hand {
            bet,
            cards: cards.clone(),
            dealt_ledger: now,
            expires_ledger: now + HAND_TTL - 1,
        };

        stats.credits -= bet;
        stats.last_played_ledger = now;
        global.credits_wagered += bet as u64;

        storage::write_hand(&env, &player, &hand);
        storage::write_player(&env, &player, &stats);
        storage::write_global(&env, &global);

        Dealt {
            player,
            bet,
            cards,
            expires_ledger: hand.expires_ledger,
        }
        .publish(&env);

        Ok(hand)
    }

    /// Replaces every card not marked in `holds`, scores the final hand,
    /// pays the player and stores the play in their history.
    pub fn draw(env: Env, player: Address, holds: Vec<bool>) -> Result<PlayRecord, Error> {
        player.require_auth();
        storage::bump_instance(&env);

        if holds.len() != HAND_SIZE {
            return Err(Error::InvalidHolds);
        }
        let hand = active_hand(&env, &player).ok_or(Error::NoActiveHand)?;

        let mut remaining = Vec::new(&env);
        for card in 0..DECK_SIZE {
            if !hand.cards.contains(card) {
                remaining.push_back(card);
            }
        }
        env.prng().shuffle(&mut remaining);

        let mut final_hand = Vec::new(&env);
        let mut next = 0;
        for (i, held) in holds.iter().enumerate() {
            if held {
                final_hand.push_back(hand.cards.get_unchecked(i as u32));
            } else {
                final_hand.push_back(remaining.get_unchecked(next));
                next += 1;
            }
        }

        let rank = evaluate(&final_hand);
        let payout = hand.bet * payout_multiplier(rank, hand.bet, MAX_BET);
        let now = env.ledger().sequence();

        let mut stats = storage::read_player(&env, &player).unwrap_or_else(new_player);
        let record = PlayRecord {
            index: stats.hands_played,
            bet: hand.bet,
            dealt: hand.cards.clone(),
            held: holds.clone(),
            final_hand: final_hand.clone(),
            rank,
            payout,
            ledger: now,
        };

        stats.credits += payout;
        stats.hands_played += 1;
        if payout > 0 {
            stats.hands_won += 1;
        }
        if rank > stats.best_rank {
            stats.best_rank = rank;
        }
        stats.last_played_ledger = now;

        let mut global = storage::read_global(&env);
        global.hands_played += 1;
        global.credits_paid += payout as u64;

        let beats_record = match storage::read_best_play(&env) {
            None => rank > HandRank::Nothing,
            Some(best) => rank > best.rank || (rank == best.rank && payout > best.payout),
        };
        if beats_record {
            storage::write_best_play(
                &env,
                &BestPlay {
                    player: player.clone(),
                    rank,
                    payout,
                    ledger: now,
                },
            );
        }

        storage::remove_hand(&env, &player);
        storage::write_play(&env, &player, &record);
        storage::write_player(&env, &player, &stats);
        storage::write_global(&env, &global);

        Drawn {
            player,
            index: record.index,
            held: holds,
            final_hand,
            rank,
            payout,
        }
        .publish(&env);

        Ok(record)
    }

    /// Refills a broke player back to `STARTING_CREDITS`, at most once per day.
    pub fn claim_credits(env: Env, player: Address) -> Result<u32, Error> {
        player.require_auth();
        storage::bump_instance(&env);

        let mut stats = storage::read_player(&env, &player).ok_or(Error::FaucetNotNeeded)?;
        if stats.credits >= STARTING_CREDITS {
            return Err(Error::FaucetNotNeeded);
        }
        if storage::faucet_cooling_down(&env, &player) {
            return Err(Error::FaucetCooldown);
        }

        stats.credits = STARTING_CREDITS;
        storage::start_faucet_cooldown(&env, &player);
        storage::write_player(&env, &player, &stats);

        CreditsClaimed {
            player,
            credits: STARTING_CREDITS,
        }
        .publish(&env);

        Ok(stats.credits)
    }

    pub fn get_player(env: Env, player: Address) -> Option<PlayerStats> {
        storage::read_player(&env, &player)
    }

    /// The hand waiting for a draw, if it has not expired.
    pub fn get_hand(env: Env, player: Address) -> Option<Hand> {
        active_hand(&env, &player)
    }

    pub fn get_play(env: Env, player: Address, index: u32) -> Option<PlayRecord> {
        storage::read_play(&env, &player, index)
    }

    /// Most recent plays first, at most `MAX_HISTORY_PAGE` entries.
    pub fn get_history(env: Env, player: Address, limit: u32) -> Vec<PlayRecord> {
        let mut history = Vec::new(&env);
        let Some(stats) = storage::read_player(&env, &player) else {
            return history;
        };
        let limit = limit.min(MAX_HISTORY_PAGE);
        let mut index = stats.hands_played;
        while index > 0 && history.len() < limit {
            index -= 1;
            if let Some(play) = storage::read_play(&env, &player, index) {
                history.push_back(play);
            }
        }
        history
    }

    pub fn can_claim(env: Env, player: Address) -> bool {
        match storage::read_player(&env, &player) {
            Some(stats) => {
                stats.credits < STARTING_CREDITS && !storage::faucet_cooling_down(&env, &player)
            }
            None => false,
        }
    }

    pub fn global_stats(env: Env) -> GlobalStats {
        storage::read_global(&env)
    }

    pub fn best_play(env: Env) -> Option<BestPlay> {
        storage::read_best_play(&env)
    }
}

fn new_player() -> PlayerStats {
    PlayerStats {
        credits: STARTING_CREDITS,
        hands_played: 0,
        hands_won: 0,
        best_rank: HandRank::Nothing,
        last_played_ledger: 0,
    }
}

fn full_deck(env: &Env) -> Vec<u32> {
    let mut deck = Vec::new(env);
    for card in 0..DECK_SIZE {
        deck.push_back(card);
    }
    deck
}

/// Returns the pending hand, treating one past its deadline as gone even if
/// someone extended the entry's TTL.
fn active_hand(env: &Env, player: &Address) -> Option<Hand> {
    storage::read_hand(env, player).filter(|hand| env.ledger().sequence() <= hand.expires_ledger)
}

#[cfg(test)]
mod test;
#[cfg(test)]
mod test_cards;
