#![cfg(test)]

use crate::cards::{evaluate, payout_multiplier, HandRank};
use soroban_sdk::{Env, Vec};

// rank: 0 = two ... 12 = ace; suit: 0..4
fn c(rank: u32, suit: u32) -> u32 {
    suit * 13 + rank
}

fn hand(env: &Env, cards: [u32; 5]) -> Vec<u32> {
    Vec::from_array(env, cards)
}

#[test]
fn evaluates_every_hand_rank() {
    let env = Env::default();
    let cases = [
        ([c(0, 0), c(3, 1), c(5, 2), c(7, 3), c(11, 0)], HandRank::Nothing),
        ([c(9, 0), c(9, 1), c(2, 2), c(4, 3), c(6, 0)], HandRank::JacksOrBetter),
        ([c(4, 0), c(4, 1), c(7, 2), c(7, 3), c(11, 0)], HandRank::TwoPair),
        ([c(2, 0), c(2, 1), c(2, 2), c(7, 3), c(11, 0)], HandRank::ThreeOfAKind),
        ([c(3, 0), c(4, 1), c(5, 2), c(6, 3), c(7, 0)], HandRank::Straight),
        ([c(0, 2), c(3, 2), c(5, 2), c(7, 2), c(11, 2)], HandRank::Flush),
        ([c(5, 0), c(5, 1), c(5, 2), c(8, 3), c(8, 0)], HandRank::FullHouse),
        ([c(6, 0), c(6, 1), c(6, 2), c(6, 3), c(8, 0)], HandRank::FourOfAKind),
        ([c(2, 3), c(3, 3), c(4, 3), c(5, 3), c(6, 3)], HandRank::StraightFlush),
        ([c(8, 1), c(9, 1), c(10, 1), c(11, 1), c(12, 1)], HandRank::RoyalFlush),
    ];
    for (cards, expected) in cases {
        assert_eq!(evaluate(&hand(&env, cards)), expected);
    }
}

#[test]
fn low_pair_does_not_pay() {
    let env = Env::default();
    let tens = hand(&env, [c(8, 0), c(8, 1), c(2, 2), c(4, 3), c(6, 0)]);
    assert_eq!(evaluate(&tens), HandRank::Nothing);
}

#[test]
fn ace_low_wheel_is_a_straight() {
    let env = Env::default();
    let wheel = hand(&env, [c(12, 0), c(0, 1), c(1, 2), c(2, 3), c(3, 0)]);
    assert_eq!(evaluate(&wheel), HandRank::Straight);
    let wheel_flush = hand(&env, [c(12, 2), c(0, 2), c(1, 2), c(2, 2), c(3, 2)]);
    assert_eq!(evaluate(&wheel_flush), HandRank::StraightFlush);
}

#[test]
fn wrap_around_is_not_a_straight() {
    let env = Env::default();
    let wrap = hand(&env, [c(11, 0), c(12, 1), c(0, 2), c(1, 3), c(2, 0)]);
    assert_eq!(evaluate(&wrap), HandRank::Nothing);
}

#[test]
fn royal_flush_bonus_only_at_max_bet() {
    assert_eq!(payout_multiplier(HandRank::RoyalFlush, 5, 5), 800);
    assert_eq!(payout_multiplier(HandRank::RoyalFlush, 4, 5), 250);
    assert_eq!(payout_multiplier(HandRank::FullHouse, 3, 5), 9);
    assert_eq!(payout_multiplier(HandRank::Nothing, 5, 5), 0);
}
