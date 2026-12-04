import { useCallback, useEffect, useRef, useState } from "react";
import {
  canClaim,
  claimCredits,
  deal as dealHand,
  draw as drawHand,
  getBestPlay,
  getGlobalStats,
  getHand,
  getHistory,
  getPlayer,
  type BestPlay,
  type GlobalStats,
  type Hand,
  type PlayRecord,
  type PlayerStats,
} from "../lib/poker";
import { readTtls, type TtlSnapshot } from "../lib/ttl";

export type Phase = "betting" | "holding" | "result";

const NO_HOLDS = [false, false, false, false, false];

export function useGame(address: string | null) {
  const [player, setPlayer] = useState<PlayerStats>();
  const [hand, setHand] = useState<Hand>();
  const [lastPlay, setLastPlay] = useState<PlayRecord>();
  const [history, setHistory] = useState<PlayRecord[]>([]);
  const [global, setGlobal] = useState<GlobalStats>();
  const [best, setBest] = useState<BestPlay>();
  const [ttl, setTtl] = useState<TtlSnapshot>();
  const [claimable, setClaimable] = useState(false);
  const [holds, setHolds] = useState<boolean[]>(NO_HOLDS);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // The wallet account can change while a refresh is in flight; responses for
  // a previous account must not overwrite the current one's state.
  const currentAddress = useRef(address);

  const phase: Phase = hand ? "holding" : lastPlay ? "result" : "betting";

  const refresh = useCallback(async () => {
    const [g, b] = await Promise.all([getGlobalStats(), getBestPlay()]);
    setGlobal(g);
    setBest(b);
    if (!address) return;
    const isStale = () => currentAddress.current !== address;

    const [p, h, hist, claim] = await Promise.all([
      getPlayer(address),
      getHand(address),
      // Old plays may be archived, which makes the simulation fail; the rest
      // of the state must still load.
      getHistory(address, 10).catch(() => [] as PlayRecord[]),
      canClaim(address),
    ]);
    if (isStale()) return;
    setPlayer(p);
    setHand(h);
    setHistory(hist);
    setClaimable(claim);
    const ttls = await readTtls(address, hist.slice(0, 5).map((play) => play.index));
    if (isStale()) return;
    setTtl(ttls);
  }, [address]);

  useEffect(() => {
    currentAddress.current = address;
    setLastPlay(undefined);
    setHolds(NO_HOLDS);
    refresh().catch((e) => setError(String(e)));
  }, [address, refresh]);

  const run = useCallback(
    async (label: string, action: () => Promise<void>) => {
      setBusy(label);
      setError(null);
      try {
        await action();
        await refresh();
      } catch (e) {
        setError(e instanceof Error ? e.message : String(e));
        await refresh().catch(() => undefined);
      } finally {
        setBusy(null);
      }
    },
    [refresh],
  );

  const deal = (bet: number) =>
    address &&
    run("Shuffling the deck…", async () => {
      setLastPlay(undefined);
      setHolds(NO_HOLDS);
      setHand(await dealHand(address, bet));
    });

  const draw = () =>
    address &&
    run("Drawing cards…", async () => {
      setLastPlay(await drawHand(address, holds));
      setHand(undefined);
    });

  const claim = () =>
    address &&
    run("Claiming free credits…", async () => {
      await claimCredits(address);
    });

  const toggleHold = (i: number) =>
    setHolds((current) => current.map((held, j) => (j === i ? !held : held)));

  return {
    phase,
    player,
    hand,
    lastPlay,
    history,
    global,
    best,
    ttl,
    claimable,
    holds,
    busy,
    error,
    deal,
    draw,
    claim,
    toggleHold,
    refresh: () => run("Refreshing…", async () => undefined),
  };
}
