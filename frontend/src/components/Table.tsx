import { useState } from "react";
import { HAND_NAMES } from "../lib/cards";
import { MAX_BET, SECONDS_PER_LEDGER } from "../lib/config";
import type { Hand, PlayRecord } from "../lib/poker";
import type { Phase } from "../hooks/useGame";
import { PlayingCard } from "./PlayingCard";

interface Props {
  phase: Phase;
  hand?: Hand;
  lastPlay?: PlayRecord;
  holds: boolean[];
  credits: number;
  busy: string | null;
  latestLedger?: number;
  onToggleHold: (i: number) => void;
  onDeal: (bet: number) => void;
  onDraw: () => void;
}

export function Table(props: Props) {
  const { phase, hand, lastPlay, holds, credits, busy } = props;
  const [bet, setBet] = useState(1);

  const cards: (number | undefined)[] =
    phase === "holding"
      ? hand!.cards
      : phase === "result"
        ? lastPlay!.final_hand
        : [undefined, undefined, undefined, undefined, undefined];

  const minutesLeft =
    hand && props.latestLedger
      ? Math.max(0, Math.round(((hand.expires_ledger - props.latestLedger) * SECONDS_PER_LEDGER) / 60))
      : undefined;

  const won = phase === "result" && !!lastPlay && lastPlay.payout > 0;
  const centerLabel = phase === "result" ? "Payout" : "Bet";
  const centerValue =
    phase === "result" ? lastPlay!.payout : phase === "holding" ? hand!.bet : bet;

  return (
    <section className="table" aria-live="polite">
      <div className="table__pot">
        <span className="table__pot-label">
          <span aria-hidden>◎</span> {centerLabel}
        </span>
        <span className={`table__pot-value${won ? " table__pot-value--win" : ""}`}>{centerValue}</span>
      </div>

      <div className="table__felt">
        <div className="table__status">
          {phase === "betting" && <span className="badge">Place your bet</span>}
          {phase === "holding" && <span className="badge badge--accent">Tap cards to hold</span>}
          {phase === "result" && lastPlay && (
            <span className={`badge ${won ? "badge--win" : "badge--lose"}`}>
              {HAND_NAMES[lastPlay.rank]}
              {won ? ` · +${lastPlay.payout}` : ""}
            </span>
          )}
        </div>

        <div className="hand">
          {cards.map((card, i) => (
            <PlayingCard
              key={`${i}-${card}`}
              card={card}
              held={phase === "holding" && holds[i]}
              replaced={phase === "result" && !lastPlay!.held[i]}
              onToggle={phase === "holding" && !busy ? () => props.onToggleHold(i) : undefined}
            />
          ))}
        </div>
      </div>

      <div className="table__bar">
        <div className="table__bar-left">
          {phase !== "holding" && (
            <div className="bet" role="group" aria-label="Bet">
              {Array.from({ length: MAX_BET }, (_, i) => i + 1).map((value) => (
                <button
                  key={value}
                  type="button"
                  className={`chip${bet === value ? " chip--active" : ""}`}
                  aria-pressed={bet === value}
                  disabled={value > credits || !!busy}
                  onClick={() => setBet(value)}
                >
                  {value}
                </button>
              ))}
            </div>
          )}
        </div>

        <div className="table__bar-center">
          {phase === "holding" ? (
            <button type="button" className="action action--draw" disabled={!!busy} onClick={props.onDraw}>
              <span aria-hidden>⇄</span> Draw
            </button>
          ) : (
            <button
              type="button"
              className="action action--deal"
              disabled={!!busy || bet > credits}
              onClick={() => props.onDeal(bet)}
            >
              <span aria-hidden>▶</span> Deal
            </button>
          )}
        </div>

        <div className="table__bar-right">
          <div className="bank">
            <span className="bank__label">Your bank</span>
            <span className="bank__value">{credits}</span>
          </div>
          {phase === "holding" && minutesLeft !== undefined && (
            <span className="timer" title="Stored in temporary storage with a 720-ledger TTL">
              Your turn <small>~{minutesLeft} min</small>
            </span>
          )}
        </div>
      </div>

      {busy && <p className="busy">{busy} Confirm in Freighter if asked.</p>}
    </section>
  );
}
