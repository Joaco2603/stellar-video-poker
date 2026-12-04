import { HAND_NAMES } from "../lib/cards";
import type { PlayRecord } from "../lib/poker";
import { PlayingCard } from "./PlayingCard";

export function PlayHistory({ plays }: { plays: PlayRecord[] }) {
  return (
    <section className="panel">
      <h2>Play trace</h2>
      <p className="hint">
        Every hand is stored on-chain with the cards dealt, the cards you held and the result.
      </p>
      {plays.length === 0 ? (
        <p className="empty">No plays yet. Deal your first hand!</p>
      ) : (
        <ol className="history">
          {plays.map((play) => (
            <li key={play.index} className="history__item">
              <div className="history__head">
                <span>#{play.index + 1}</span>
                <span className={play.payout > 0 ? "win" : "lose"}>{HAND_NAMES[play.rank]}</span>
                <span>
                  bet {play.bet} → +{play.payout}
                </span>
                <span className="muted">ledger {play.ledger}</span>
              </div>
              <div className="history__cards">
                <div className="history__row" aria-label="Dealt cards">
                  {play.dealt.map((card, i) => (
                    <PlayingCard key={i} card={card} held={play.held[i]} small />
                  ))}
                </div>
                <span className="arrow" aria-hidden>
                  →
                </span>
                <div className="history__row" aria-label="Final hand">
                  {play.final_hand.map((card, i) => (
                    <PlayingCard key={i} card={card} replaced={!play.held[i]} small />
                  ))}
                </div>
              </div>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
