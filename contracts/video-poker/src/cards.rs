//! Card model and Jacks-or-Better hand evaluation.
//!
//! A card is a `u32` in `0..52`: `rank = card % 13` (0 = two ... 12 = ace)
//! and `suit = card / 13` (0 = clubs, 1 = diamonds, 2 = hearts, 3 = spades).

use soroban_sdk::{contracttype, Vec};

pub const DECK_SIZE: u32 = 52;
pub const HAND_SIZE: u32 = 5;

const RANK_JACK: u32 = 9;
const RANK_ACE: u32 = 12;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum HandRank {
    Nothing = 0,
    JacksOrBetter = 1,
    TwoPair = 2,
    ThreeOfAKind = 3,
    Straight = 4,
    Flush = 5,
    FullHouse = 6,
    FourOfAKind = 7,
    StraightFlush = 8,
    RoyalFlush = 9,
}

pub fn rank_of(card: u32) -> u32 {
    card % 13
}

pub fn suit_of(card: u32) -> u32 {
    card / 13
}

/// Evaluates a five-card hand. The caller guarantees five distinct cards.
pub fn evaluate(hand: &Vec<u32>) -> HandRank {
    let mut counts = [0u32; 13];
    let mut first_suit = None;
    let mut flush = true;

    for card in hand.iter() {
        counts[rank_of(card) as usize] += 1;
        match first_suit {
            None => first_suit = Some(suit_of(card)),
            Some(s) if s != suit_of(card) => flush = false,
            _ => {}
        }
    }

    let straight_high = straight_high_rank(&counts);

    if let Some(high) = straight_high {
        if flush {
            return if high == RANK_ACE {
                HandRank::RoyalFlush
            } else {
                HandRank::StraightFlush
            };
        }
    }

    let mut pairs = 0;
    let mut trips = false;
    let mut quads = false;
    let mut high_pair = false;
    for (rank, &count) in counts.iter().enumerate() {
        match count {
            4 => quads = true,
            3 => trips = true,
            2 => {
                pairs += 1;
                if rank as u32 >= RANK_JACK {
                    high_pair = true;
                }
            }
            _ => {}
        }
    }

    if quads {
        HandRank::FourOfAKind
    } else if trips && pairs == 1 {
        HandRank::FullHouse
    } else if flush {
        HandRank::Flush
    } else if straight_high.is_some() {
        HandRank::Straight
    } else if trips {
        HandRank::ThreeOfAKind
    } else if pairs == 2 {
        HandRank::TwoPair
    } else if high_pair {
        HandRank::JacksOrBetter
    } else {
        HandRank::Nothing
    }
}

/// Returns the highest rank of a straight, treating A-2-3-4-5 as a five-high straight.
fn straight_high_rank(counts: &[u32; 13]) -> Option<u32> {
    if counts.iter().any(|&c| c > 1) {
        return None;
    }
    let wheel = [12usize, 0, 1, 2, 3];
    if wheel.iter().all(|&r| counts[r] == 1) {
        return Some(3);
    }
    (4..13u32).find(|&high| (high - 4..=high).all(|r| counts[r as usize] == 1))
}

/// Payout multiplier per credit bet (classic 9/6 Jacks or Better table).
/// A royal flush with the maximum bet pays the 800x bonus.
pub fn payout_multiplier(rank: HandRank, bet: u32, max_bet: u32) -> u32 {
    match rank {
        HandRank::Nothing => 0,
        HandRank::JacksOrBetter => 1,
        HandRank::TwoPair => 2,
        HandRank::ThreeOfAKind => 3,
        HandRank::Straight => 4,
        HandRank::Flush => 6,
        HandRank::FullHouse => 9,
        HandRank::FourOfAKind => 25,
        HandRank::StraightFlush => 50,
        HandRank::RoyalFlush => {
            if bet == max_bet {
                800
            } else {
                250
            }
        }
    }
}
