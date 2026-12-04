use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Bet must be between 1 and MAX_BET credits.
    InvalidBet = 1,
    /// The player does not have enough credits for this bet.
    InsufficientCredits = 2,
    /// The player must draw the current hand before dealing a new one.
    HandInProgress = 3,
    /// There is no hand to draw, or it expired.
    NoActiveHand = 4,
    /// Holds must contain exactly five flags.
    InvalidHolds = 5,
    /// Free credits were already claimed in the last 24 hours.
    FaucetCooldown = 6,
    /// Free credits are only given to players below the starting balance.
    FaucetNotNeeded = 7,
}
