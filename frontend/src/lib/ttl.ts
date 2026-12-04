import { Address, nativeToScVal, rpc, xdr } from "@stellar/stellar-sdk";
import { CONTRACT_ID, RPC_URL } from "./config";

const server = new rpc.Server(RPC_URL);

export type Durability = "persistent" | "temporary" | "instance";

export interface TtlEntry {
  label: string;
  durability: Durability;
  /** Last ledger the entry is live; undefined when it does not exist (or expired). */
  liveUntil?: number;
}

export interface TtlSnapshot {
  latestLedger: number;
  entries: TtlEntry[];
}

interface KeySpec {
  label: string;
  durability: Durability;
  key: xdr.LedgerKey;
}

/** Encodes a `DataKey` enum variant the same way `#[contracttype]` does. */
function dataKey(variant: string, ...args: xdr.ScVal[]): xdr.ScVal {
  return xdr.ScVal.scvVec([xdr.ScVal.scvSymbol(variant), ...args]);
}

function contractData(scKey: xdr.ScVal, durability: "persistent" | "temporary") {
  return xdr.LedgerKey.contractData(
    new xdr.LedgerKeyContractData({
      contract: new Address(CONTRACT_ID).toScAddress(),
      key: scKey,
      durability:
        durability === "persistent"
          ? xdr.ContractDataDurability.persistent()
          : xdr.ContractDataDurability.temporary(),
    }),
  );
}

function specs(player: string, playIndexes: number[]): KeySpec[] {
  const who = new Address(player).toScVal();
  return [
    {
      label: "Contract instance (global stats, best hand)",
      durability: "instance",
      key: contractData(xdr.ScVal.scvLedgerKeyContractInstance(), "persistent"),
    },
    {
      label: "Your profile & credits",
      durability: "persistent",
      key: contractData(dataKey("Player", who), "persistent"),
    },
    {
      label: "Hand in progress",
      durability: "temporary",
      key: contractData(dataKey("Hand", who), "temporary"),
    },
    {
      label: "Faucet cooldown",
      durability: "temporary",
      key: contractData(dataKey("Faucet", who), "temporary"),
    },
    ...playIndexes.map((index) => ({
      label: `Play #${index + 1}`,
      durability: "persistent" as const,
      key: contractData(
        dataKey("Play", who, nativeToScVal(index, { type: "u32" })),
        "persistent",
      ),
    })),
  ];
}

/** Reads the live TTL of every storage entry the contract keeps for a player. */
export async function readTtls(player: string, playIndexes: number[]): Promise<TtlSnapshot> {
  const list = specs(player, playIndexes);
  const response = await server.getLedgerEntries(...list.map((s) => s.key));
  const byKey = new Map(
    response.entries.map((e) => [e.key.toXDR("base64"), e.liveUntilLedgerSeq]),
  );
  return {
    latestLedger: response.latestLedger,
    entries: list.map((s) => ({
      label: s.label,
      durability: s.durability,
      liveUntil: byKey.get(s.key.toXDR("base64")),
    })),
  };
}

export async function latestLedger(): Promise<number> {
  return (await server.getLatestLedger()).sequence;
}
