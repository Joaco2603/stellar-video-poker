import {
  Client,
  Errors,
  type BestPlay,
  type GlobalStats,
  type Hand,
  type PlayRecord,
  type PlayerStats,
} from "../contracts/videoPoker";
import { CONTRACT_ID, NETWORK_PASSPHRASE, RPC_URL } from "./config";
import { signWithFreighter } from "./wallet";

export type { BestPlay, GlobalStats, Hand, PlayRecord, PlayerStats };

const FRIENDLY_ERRORS: Record<string, string> = {
  InvalidBet: "Bet must be between 1 and 5 credits.",
  InsufficientCredits: "Not enough credits for that bet.",
  HandInProgress: "Finish your current hand first.",
  NoActiveHand: "Your hand expired. Deal a new one.",
  InvalidHolds: "Pick holds for exactly five cards.",
  FaucetCooldown: "Free credits are cooling down. Come back tomorrow.",
  FaucetNotNeeded: "You still have credits to play.",
};

export class GameError extends Error {}

function client(publicKey?: string) {
  return new Client({
    contractId: CONTRACT_ID,
    networkPassphrase: NETWORK_PASSPHRASE,
    rpcUrl: RPC_URL,
    publicKey,
    signTransaction: signWithFreighter,
  });
}

interface ContractResult<T> {
  isErr(): boolean;
  unwrap(): T;
  unwrapErr(): { message: string };
}

function unwrap<T>(result: ContractResult<T>): T {
  if (result.isErr()) {
    const code = result.unwrapErr().message;
    throw new GameError(FRIENDLY_ERRORS[code] ?? code);
  }
  return result.unwrap();
}

/**
 * Simulates first so contract errors surface before asking for a signature,
 * then signs and submits. The returned value comes from the confirmed
 * transaction, not the simulation: the deck shuffle depends on the ledger
 * the transaction lands in.
 */
async function submit<T>(
  tx: { result: ContractResult<T>; signAndSend(): Promise<{ result: ContractResult<T> }> },
): Promise<T> {
  unwrap(tx.result);
  const sent = await tx.signAndSend();
  return unwrap(sent.result);
}

export async function deal(player: string, bet: number): Promise<Hand> {
  return submit(await client(player).deal({ player, bet }));
}

export async function draw(player: string, holds: boolean[]): Promise<PlayRecord> {
  return submit(await client(player).draw({ player, holds }));
}

export async function claimCredits(player: string): Promise<number> {
  return submit(await client(player).claim_credits({ player }));
}

export async function getPlayer(player: string): Promise<PlayerStats | undefined> {
  return (await client().get_player({ player })).result;
}

export async function getHand(player: string): Promise<Hand | undefined> {
  return (await client().get_hand({ player })).result;
}

export async function getHistory(player: string, limit = 10): Promise<PlayRecord[]> {
  return (await client().get_history({ player, limit })).result;
}

export async function canClaim(player: string): Promise<boolean> {
  return (await client().can_claim({ player })).result;
}

export async function getGlobalStats(): Promise<GlobalStats> {
  return (await client().global_stats()).result;
}

export async function getBestPlay(): Promise<BestPlay | undefined> {
  return (await client().best_play()).result;
}

export { Errors };
