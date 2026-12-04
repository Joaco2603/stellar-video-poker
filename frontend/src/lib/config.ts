import { networks } from "../contracts/videoPoker";

export const RPC_URL =
  import.meta.env.VITE_RPC_URL ?? "https://soroban-testnet.stellar.org";
export const NETWORK_PASSPHRASE = networks.testnet.networkPassphrase;
export const CONTRACT_ID =
  import.meta.env.VITE_CONTRACT_ID ?? networks.testnet.contractId;

export const SECONDS_PER_LEDGER = 5;
export const MAX_BET = 5;
export const STARTING_CREDITS = 100;
