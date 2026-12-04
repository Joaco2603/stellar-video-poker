#![cfg(test)]

use super::*;
use crate::storage::{
    DataKey, FAUCET_COOLDOWN, HALL_OF_FAME_TTL, PLAYER_BUMP_TO, PLAY_TTL,
};
use soroban_sdk::testutils::{storage::Instance, storage::Persistent, storage::Temporary, Address as _, Ledger};
use soroban_sdk::{vec, Env};

struct Setup {
    env: Env,
    id: Address,
    client: VideoPokerClient<'static>,
    player: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    // Mirror the testnet archival settings.
    env.ledger().with_mut(|li| {
        li.sequence_number = 1_000;
        li.min_temp_entry_ttl = 720;
        li.min_persistent_entry_ttl = 120_960;
        li.max_entry_ttl = 3_110_400;
    });
    let id = env.register(VideoPoker, ());
    let client = VideoPokerClient::new(&env, &id);
    let player = Address::generate(&env);
    Setup {
        env,
        id,
        client,
        player,
    }
}

fn set_credits(s: &Setup, credits: u32) {
    let mut stats = s.client.get_player(&s.player).unwrap();
    stats.credits = credits;
    s.env.as_contract(&s.id, || {
        storage::write_player(&s.env, &s.player, &stats);
    });
}

fn advance(env: &Env, ledgers: u32) {
    env.ledger().with_mut(|li| li.sequence_number += ledgers);
}

fn hold_all(env: &Env) -> Vec<bool> {
    vec![env, true, true, true, true, true]
}

#[test]
fn deal_takes_bet_and_deals_five_distinct_cards() {
    let s = setup();
    let hand = s.client.deal(&s.player, &3);

    assert_eq!(hand.bet, 3);
    assert_eq!(hand.cards.len(), 5);
    for (i, card) in hand.cards.iter().enumerate() {
        assert!(card < 52);
        for other in hand.cards.slice(i as u32 + 1..).iter() {
            assert_ne!(card, other);
        }
    }
    assert_eq!(s.client.get_player(&s.player).unwrap().credits, 97);
    assert_eq!(s.client.get_hand(&s.player), Some(hand));
    assert_eq!(s.client.global_stats().players, 1);
    assert_eq!(s.client.global_stats().credits_wagered, 3);
}

#[test]
fn rejects_invalid_bets() {
    let s = setup();
    assert_eq!(s.client.try_deal(&s.player, &0), Err(Ok(Error::InvalidBet)));
    assert_eq!(s.client.try_deal(&s.player, &6), Err(Ok(Error::InvalidBet)));
    assert_eq!(s.client.get_player(&s.player), None);
}

#[test]
fn cannot_deal_twice_without_drawing() {
    let s = setup();
    s.client.deal(&s.player, &1);
    assert_eq!(s.client.try_deal(&s.player, &1), Err(Ok(Error::HandInProgress)));
}

#[test]
fn rejects_bet_above_credits() {
    let s = setup();
    s.client.deal(&s.player, &1);
    s.client.draw(&s.player, &hold_all(&s.env));
    set_credits(&s, 2);
    assert_eq!(
        s.client.try_deal(&s.player, &3),
        Err(Ok(Error::InsufficientCredits))
    );
}

#[test]
fn draw_requires_a_hand_and_five_holds() {
    let s = setup();
    assert_eq!(
        s.client.try_draw(&s.player, &hold_all(&s.env)),
        Err(Ok(Error::NoActiveHand))
    );
    s.client.deal(&s.player, &1);
    assert_eq!(
        s.client.try_draw(&s.player, &vec![&s.env, true, false]),
        Err(Ok(Error::InvalidHolds))
    );
}

#[test]
fn holding_everything_keeps_the_hand_and_pays_by_the_table() {
    let s = setup();
    let hand = s.client.deal(&s.player, &5);
    let play = s.client.draw(&s.player, &hold_all(&s.env));

    assert_eq!(play.final_hand, hand.cards);
    assert_eq!(play.rank, cards::evaluate(&hand.cards));
    assert_eq!(play.payout, 5 * cards::payout_multiplier(play.rank, 5, MAX_BET));

    let stats = s.client.get_player(&s.player).unwrap();
    assert_eq!(stats.credits, 95 + play.payout);
    assert_eq!(stats.hands_played, 1);
    assert_eq!(s.client.get_hand(&s.player), None);
    assert_eq!(s.client.get_play(&s.player, &0), Some(play));
}

#[test]
fn draw_replaces_only_discarded_cards_with_unseen_cards() {
    let s = setup();
    let hand = s.client.deal(&s.player, &1);
    let holds = vec![&s.env, true, false, true, false, false];
    let play = s.client.draw(&s.player, &holds);

    assert_eq!(play.final_hand.get(0), hand.cards.get(0));
    assert_eq!(play.final_hand.get(2), hand.cards.get(2));
    for i in [1u32, 3, 4] {
        let card = play.final_hand.get(i).unwrap();
        assert!(!hand.cards.contains(card), "replacement was already dealt");
    }
}

#[test]
fn abandoned_hand_expires_and_a_new_one_can_be_dealt() {
    let s = setup();
    let hand = s.client.deal(&s.player, &2);
    let key = DataKey::Hand(s.player.clone());
    let ttl = s
        .env
        .as_contract(&s.id, || s.env.storage().temporary().get_ttl(&key));
    assert_eq!(ttl, storage::HAND_TTL);

    advance(&s.env, hand.expires_ledger - 1_000 + 1);
    assert_eq!(s.client.get_hand(&s.player), None);
    assert_eq!(
        s.client.try_draw(&s.player, &hold_all(&s.env)),
        Err(Ok(Error::NoActiveHand))
    );
    // The bet of the abandoned hand is lost.
    s.client.deal(&s.player, &1);
    assert_eq!(s.client.get_player(&s.player).unwrap().credits, 97);
}

#[test]
fn extended_ttl_does_not_keep_an_expired_hand_drawable() {
    let s = setup();
    let hand = s.client.deal(&s.player, &1);
    s.env.as_contract(&s.id, || {
        s.env
            .storage()
            .temporary()
            .extend_ttl(&DataKey::Hand(s.player.clone()), 10_000, 10_000);
    });

    advance(&s.env, hand.expires_ledger - 1_000 + 1);
    assert_eq!(s.client.get_hand(&s.player), None);
    assert_eq!(
        s.client.try_draw(&s.player, &hold_all(&s.env)),
        Err(Ok(Error::NoActiveHand))
    );
}

#[test]
fn deal_bumps_the_instance_ttl() {
    let s = setup();
    s.client.deal(&s.player, &1);
    let ttl = s
        .env
        .as_contract(&s.id, || s.env.storage().instance().get_ttl());
    assert_eq!(ttl, storage::INSTANCE_BUMP_TO);
}

#[test]
fn every_play_is_traced_with_tiered_ttl() {
    let s = setup();
    s.client.deal(&s.player, &1);
    let play = s.client.draw(&s.player, &hold_all(&s.env));

    let (player_ttl, play_ttl) = s.env.as_contract(&s.id, || {
        let storage = s.env.storage().persistent();
        (
            storage.get_ttl(&DataKey::Player(s.player.clone())),
            storage.get_ttl(&DataKey::Play(s.player.clone(), 0)),
        )
    });
    assert_eq!(player_ttl, PLAYER_BUMP_TO);
    let expected = if play.rank >= HandRank::FourOfAKind {
        HALL_OF_FAME_TTL
    } else {
        PLAY_TTL
    };
    assert_eq!(play_ttl, expected);
}

#[test]
fn hall_of_fame_plays_live_longer() {
    let s = setup();
    let record = PlayRecord {
        index: 0,
        bet: 5,
        dealt: vec![&s.env, 8, 9, 10, 11, 12],
        held: hold_all(&s.env),
        final_hand: vec![&s.env, 8, 9, 10, 11, 12],
        rank: HandRank::RoyalFlush,
        payout: 4_000,
        ledger: 1_000,
    };
    let ttl = s.env.as_contract(&s.id, || {
        storage::write_play(&s.env, &s.player, &record);
        s.env
            .storage()
            .persistent()
            .get_ttl(&DataKey::Play(s.player.clone(), 0))
    });
    assert_eq!(ttl, HALL_OF_FAME_TTL);
}

#[test]
fn history_returns_latest_plays_first() {
    let s = setup();
    for _ in 0..3 {
        s.client.deal(&s.player, &1);
        s.client.draw(&s.player, &hold_all(&s.env));
    }
    let history = s.client.get_history(&s.player, &2);
    assert_eq!(history.len(), 2);
    assert_eq!(history.get(0).unwrap().index, 2);
    assert_eq!(history.get(1).unwrap().index, 1);
    assert_eq!(s.client.global_stats().hands_played, 3);
}

#[test]
fn faucet_refills_once_per_day() {
    let s = setup();
    assert_eq!(
        s.client.try_claim_credits(&s.player),
        Err(Ok(Error::FaucetNotNeeded))
    );

    s.client.deal(&s.player, &1);
    s.client.draw(&s.player, &hold_all(&s.env));
    set_credits(&s, 0);

    assert!(s.client.can_claim(&s.player));
    assert_eq!(s.client.claim_credits(&s.player), STARTING_CREDITS);
    let ttl = s.env.as_contract(&s.id, || {
        s.env
            .storage()
            .temporary()
            .get_ttl(&DataKey::Faucet(s.player.clone()))
    });
    assert_eq!(ttl, FAUCET_COOLDOWN);

    set_credits(&s, 0);
    assert!(!s.client.can_claim(&s.player));
    assert_eq!(
        s.client.try_claim_credits(&s.player),
        Err(Ok(Error::FaucetCooldown))
    );

    advance(&s.env, FAUCET_COOLDOWN);
    assert_eq!(s.client.claim_credits(&s.player), STARTING_CREDITS);
}

#[test]
fn best_play_tracks_the_strongest_hand() {
    let s = setup();
    assert_eq!(s.client.best_play(), None);
    for _ in 0..30 {
        s.client.deal(&s.player, &1);
        s.client.draw(&s.player, &hold_all(&s.env));
    }
    let best_rank = s.client.get_player(&s.player).unwrap().best_rank;
    match s.client.best_play() {
        Some(best) => assert_eq!(best.rank, best_rank),
        None => assert_eq!(best_rank, HandRank::Nothing),
    }
}
