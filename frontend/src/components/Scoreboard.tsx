import { HAND_NAMES } from "../lib/cards";
import type { BestPlay, GlobalStats, PlayerStats } from "../lib/poker";

interface Props {
  player?: PlayerStats;
  global?: GlobalStats;
  best?: BestPlay;
  address: string | null;
  claimable: boolean;
  busy: boolean;
  onClaim: () => void;
}

const short = (address: string) => `${address.slice(0, 4)}…${address.slice(-4)}`;

export function Scoreboard({ player, global, best, address, claimable, busy, onClaim }: Props) {
  return (
    <section className="panel scoreboard">
      <div className="stat stat--big">
        <span className="stat__label">Credits</span>
        <span className="stat__value">{player?.credits ?? (address ? 100 : "—")}</span>
      </div>
      <div className="stat">
        <span className="stat__label">Hands</span>
        <span className="stat__value">{player?.hands_played ?? 0}</span>
      </div>
      <div className="stat">
        <span className="stat__label">Wins</span>
        <span className="stat__value">{player?.hands_won ?? 0}</span>
      </div>
      <div className="stat">
        <span className="stat__label">Your best</span>
        <span className="stat__value stat__value--text">
          {player ? HAND_NAMES[player.best_rank] : "—"}
        </span>
      </div>
      {claimable && (
        <button type="button" className="btn btn--gold" disabled={busy} onClick={onClaim}>
          Claim 100 free credits
        </button>
      )}
      <div className="scoreboard__global">
        <span>
          🌍 {global?.hands_played ?? 0} hands by {global?.players ?? 0} players
        </span>
        <span>
          🏆 Table record:{" "}
          {best ? `${HAND_NAMES[best.rank]} (+${best.payout}) by ${short(best.player)}` : "none yet"}
        </span>
      </div>
    </section>
  );
}
