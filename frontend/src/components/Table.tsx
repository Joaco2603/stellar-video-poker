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

  return (
    <section className="table" aria-live="polite">
      <div className="table__status">
        {phase === "betting" && "Place your bet and deal."}
        {phase === "holding" && (
          <>
            Tap the cards you want to <strong>hold</strong>, then draw.
            {minutesLeft !== undefined && (
              <span className="ttl-chip" title="Stored in temporary storage with a 720-ledger TTL">
                ⏳ hand expires in ~{minutesLeft} min
              </span>
            )}
          </>
        )}
        {phase === "result" && lastPlay && (
          <span className={lastPlay.payout > 0 ? "win" : "lose"}>
            {HAND_NAMES[lastPlay.rank]}
            {lastPlay.payout > 0 ? ` — you win ${lastPlay.payout} credits!` : " — better luck next hand."}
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

      <div className="controls">
        {phase === "holding" ? (
          <button type="button" className="btn btn--primary" disabled={!!busy} onClick={props.onDraw}>
            Draw
          </button>
        ) : (
          <>
            <div className="bet" role="group" aria-label="Bet">
              <span>Bet</span>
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
            <button
              type="button"
              className="btn btn--primary"
              disabled={!!busy || bet > credits}
              onClick={() => props.onDeal(bet)}
            >
              Deal
            </button>
          </>
        )}
      </div>
      {busy && <p className="busy">{busy} Confirm in Freighter if asked.</p>}
    </section>
  );
}
