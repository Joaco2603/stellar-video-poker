import { SECONDS_PER_LEDGER } from "../lib/config";
import type { TtlSnapshot } from "../lib/ttl";

function humanize(ledgers: number): string {
  const seconds = ledgers * SECONDS_PER_LEDGER;
  if (seconds >= 86_400) return `${(seconds / 86_400).toFixed(1)} days`;
  if (seconds >= 3_600) return `${(seconds / 3_600).toFixed(1)} h`;
  return `${Math.max(0, Math.round(seconds / 60))} min`;
}

export function TtlPanel({ snapshot }: { snapshot?: TtlSnapshot }) {
  return (
    <section className="panel">
      <h2>Storage TTL, live</h2>
      <p className="hint">
        Read straight from the RPC. Temporary entries vanish when they expire; persistent ones get
        archived and can be restored.
      </p>
      {!snapshot ? (
        <p className="empty">Connect your wallet to inspect your entries.</p>
      ) : (
        <ul className="ttl">
          {snapshot.entries.map((entry) => {
            const left = entry.liveUntil ? entry.liveUntil - snapshot.latestLedger : undefined;
            return (
              <li key={entry.label} className="ttl__item">
                <span className={`tag tag--${entry.durability}`}>{entry.durability}</span>
                <span className="ttl__label">{entry.label}</span>
                <span className="ttl__value">
                  {left === undefined ? (
                    <em className="muted">not stored</em>
                  ) : (
                    <>
                      {humanize(left)} <small className="muted">({left.toLocaleString()} ledgers)</small>
                    </>
                  )}
                </span>
              </li>
            );
          })}
        </ul>
      )}
      {snapshot && <p className="muted small">Latest ledger: {snapshot.latestLedger.toLocaleString()}</p>}
    </section>
  );
}
