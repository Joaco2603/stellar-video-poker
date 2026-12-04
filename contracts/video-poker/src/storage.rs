//! Storage layout and TTL policy.
//!
//! Every piece of state lives in the storage class that matches how long it
//! must survive (ledgers close every ~5s, 17_280 ledgers per day):
//!
//! | Data                 | Storage    | TTL policy                                          |
//! |----------------------|------------|-----------------------------------------------------|
//! | Global stats, record | instance   | bumped to 30d on every call (threshold 7d)          |
//! | Player profile       | persistent | bumped to ~180d on every play (threshold 30d)       |
//! | Play history entry   | persistent | 30d, or ~180d for "hall of fame" hands (quads+)     |
//! | Hand in progress     | temporary  | 1h; an abandoned hand is deleted by the network     |
//! | Faucet cooldown      | temporary  | 1d; the entry existing *is* the cooldown            |

use soroban_sdk::{contracttype, Address, Env, Vec};

use crate::cards::HandRank;

pub const DAY_IN_LEDGERS: u32 = 17_280;

/// Instance storage: global data shared by every player.
pub const INSTANCE_BUMP_THRESHOLD: u32 = 7 * DAY_IN_LEDGERS;
pub const INSTANCE_BUMP_TO: u32 = 30 * DAY_IN_LEDGERS;

/// Player profiles: active players keep their profile alive for ~6 months.
pub const PLAYER_BUMP_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
pub const PLAYER_BUMP_TO: u32 = 179 * DAY_IN_LEDGERS;

/// Ordinary plays stay live for a month, then get archived (still restorable).
pub const PLAY_TTL: u32 = 30 * DAY_IN_LEDGERS;
/// Hall-of-fame plays (four of a kind or better) stay live for ~6 months.
pub const HALL_OF_FAME_TTL: u32 = 179 * DAY_IN_LEDGERS;
pub const HALL_OF_FAME_MIN_RANK: HandRank = HandRank::FourOfAKind;

/// Initial TTL of a dealt hand. 720 ledgers is the current testnet
/// `min_temp_entry_ttl` network setting, not a protocol constant. The draw
/// deadline is enforced by `Hand::expires_ledger`, not by this TTL.
pub const HAND_TTL: u32 = 720;

/// Free credits can be claimed once per day.
pub const FAUCET_COOLDOWN: u32 = DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// instance: aggregated numbers for the whole table.
    Global,
    /// instance: the best hand ever played on this contract.
    BestPlay,
    /// persistent: a player's profile and credits.
    Player(Address),
    /// persistent: one entry per finished play, indexed from 0.
    Play(Address, u32),
    /// temporary: the hand currently waiting for a draw.
    Hand(Address),
    /// temporary: present while the faucet is cooling down.
    Faucet(Address),
}

#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GlobalStats {
    pub hands_played: u32,
    pub credits_wagered: u64,
    pub credits_paid: u64,
    pub players: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerStats {
    pub credits: u32,
    pub hands_played: u32,
    pub hands_won: u32,
    pub best_rank: HandRank,
    pub last_played_ledger: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hand {
    pub bet: u32,
    pub cards: Vec<u32>,
    pub dealt_ledger: u32,
    /// Checked on draw: TTL expiry alone is not a security boundary,
    /// because anyone can extend the TTL of any entry.
    pub expires_ledger: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayRecord {
    pub index: u32,
    pub bet: u32,
    pub dealt: Vec<u32>,
    pub held: Vec<bool>,
    pub final_hand: Vec<u32>,
    pub rank: HandRank,
    pub payout: u32,
    pub ledger: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BestPlay {
    pub player: Address,
    pub rank: HandRank,
    pub payout: u32,
    pub ledger: u32,
}

pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_TO);
}

pub fn read_global(env: &Env) -> GlobalStats {
    env.storage()
        .instance()
        .get(&DataKey::Global)
        .unwrap_or_default()
}

pub fn write_global(env: &Env, stats: &GlobalStats) {
    env.storage().instance().set(&DataKey::Global, stats);
}

pub fn read_best_play(env: &Env) -> Option<BestPlay> {
    env.storage().instance().get(&DataKey::BestPlay)
}

pub fn write_best_play(env: &Env, best: &BestPlay) {
    env.storage().instance().set(&DataKey::BestPlay, best);
}

pub fn read_player(env: &Env, player: &Address) -> Option<PlayerStats> {
    env.storage()
        .persistent()
        .get(&DataKey::Player(player.clone()))
}

pub fn write_player(env: &Env, player: &Address, stats: &PlayerStats) {
    let key = DataKey::Player(player.clone());
    env.storage().persistent().set(&key, stats);
    env.storage()
        .persistent()
        .extend_ttl(&key, PLAYER_BUMP_THRESHOLD, PLAYER_BUMP_TO);
}

pub fn read_play(env: &Env, player: &Address, index: u32) -> Option<PlayRecord> {
    env.storage()
        .persistent()
        .get(&DataKey::Play(player.clone(), index))
}

pub fn write_play(env: &Env, player: &Address, record: &PlayRecord) {
    let key = DataKey::Play(player.clone(), record.index);
    env.storage().persistent().set(&key, record);
    let ttl = if record.rank >= HALL_OF_FAME_MIN_RANK {
        HALL_OF_FAME_TTL
    } else {
        PLAY_TTL
    };
    env.storage().persistent().extend_ttl(&key, ttl, ttl);
}

pub fn read_hand(env: &Env, player: &Address) -> Option<Hand> {
    env.storage()
        .temporary()
        .get(&DataKey::Hand(player.clone()))
}

pub fn write_hand(env: &Env, player: &Address, hand: &Hand) {
    let key = DataKey::Hand(player.clone());
    env.storage().temporary().set(&key, hand);
    env.storage().temporary().extend_ttl(&key, HAND_TTL, HAND_TTL);
}

pub fn remove_hand(env: &Env, player: &Address) {
    env.storage()
        .temporary()
        .remove(&DataKey::Hand(player.clone()));
}

pub fn faucet_cooling_down(env: &Env, player: &Address) -> bool {
    env.storage()
        .temporary()
        .get::<_, u32>(&DataKey::Faucet(player.clone()))
        .is_some_and(|claimed| env.ledger().sequence() < claimed + FAUCET_COOLDOWN)
}

pub fn start_faucet_cooldown(env: &Env, player: &Address) {
    let key = DataKey::Faucet(player.clone());
    env.storage()
        .temporary()
        .set(&key, &env.ledger().sequence());
    env.storage()
        .temporary()
        .extend_ttl(&key, FAUCET_COOLDOWN, FAUCET_COOLDOWN);
}
