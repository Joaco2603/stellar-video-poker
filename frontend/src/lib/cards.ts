import { HandRank } from "../contracts/videoPoker";

const RANKS = ["2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A"];
const SUITS = ["♣", "♦", "♥", "♠"];

export interface CardFace {
  rank: string;
  suit: string;
  red: boolean;
}

/** Mirrors the contract encoding: rank = card % 13, suit = card / 13. */
export function cardFace(card: number): CardFace {
  const suit = Math.floor(card / 13);
  return { rank: RANKS[card % 13], suit: SUITS[suit], red: suit === 1 || suit === 2 };
}

export const HAND_NAMES: Record<HandRank, string> = {
  [HandRank.Nothing]: "No win",
  [HandRank.JacksOrBetter]: "Jacks or Better",
  [HandRank.TwoPair]: "Two Pair",
  [HandRank.ThreeOfAKind]: "Three of a Kind",
  [HandRank.Straight]: "Straight",
  [HandRank.Flush]: "Flush",
  [HandRank.FullHouse]: "Full House",
  [HandRank.FourOfAKind]: "Four of a Kind",
  [HandRank.StraightFlush]: "Straight Flush",
  [HandRank.RoyalFlush]: "Royal Flush",
};

/** Same 9/6 table the contract pays, best hand first. */
export const PAY_TABLE: { rank: HandRank; multiplier: number; maxBet?: number }[] = [
  { rank: HandRank.RoyalFlush, multiplier: 250, maxBet: 800 },
  { rank: HandRank.StraightFlush, multiplier: 50 },
  { rank: HandRank.FourOfAKind, multiplier: 25 },
  { rank: HandRank.FullHouse, multiplier: 9 },
  { rank: HandRank.Flush, multiplier: 6 },
  { rank: HandRank.Straight, multiplier: 4 },
  { rank: HandRank.ThreeOfAKind, multiplier: 3 },
  { rank: HandRank.TwoPair, multiplier: 2 },
  { rank: HandRank.JacksOrBetter, multiplier: 1 },
];

export { HandRank };
