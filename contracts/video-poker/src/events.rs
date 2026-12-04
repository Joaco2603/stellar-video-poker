//! Contract events: every deal and draw is traced on-chain, so the full
//! history of plays can be rebuilt from events even after storage expires.

use soroban_sdk::{contractevent, Address, Vec};

use crate::cards::HandRank;

#[contractevent(topics = ["poker", "dealt"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dealt {
    #[topic]
    pub player: Address,
    pub bet: u32,
    pub cards: Vec<u32>,
    pub expires_ledger: u32,
}

#[contractevent(topics = ["poker", "drawn"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Drawn {
    #[topic]
    pub player: Address,
    pub index: u32,
    pub held: Vec<bool>,
    pub final_hand: Vec<u32>,
    pub rank: HandRank,
    pub payout: u32,
}

#[contractevent(topics = ["poker", "faucet"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreditsClaimed {
    #[topic]
    pub player: Address,
    pub credits: u32,
}
