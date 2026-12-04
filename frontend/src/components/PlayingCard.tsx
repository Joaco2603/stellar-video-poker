import { cardFace } from "../lib/cards";

interface Props {
  card?: number;
  held?: boolean;
  onToggle?: () => void;
  replaced?: boolean;
  small?: boolean;
}

export function PlayingCard({ card, held, onToggle, replaced, small }: Props) {
  if (card === undefined) {
    return <div className={`card card--back${small ? " card--small" : ""}`} aria-label="Face-down card" />;
  }
  const face = cardFace(card);
  const classes = [
    "card",
    face.red ? "card--red" : "",
    held ? "card--held" : "",
    replaced ? "card--new" : "",
    small ? "card--small" : "",
    onToggle ? "card--clickable" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const content = (
    <>
      <span className="card__corner">
        {face.rank}
        <br />
        {face.suit}
      </span>
      <span className="card__suit">{face.suit}</span>
      {held && <span className="card__badge">HELD</span>}
    </>
  );

  return onToggle ? (
    <button
      type="button"
      className={classes}
      onClick={onToggle}
      aria-pressed={held}
      aria-label={`${face.rank} of ${face.suit}${held ? ", held" : ""}`}
    >
      {content}
    </button>
  ) : (
    <div className={classes} aria-label={`${face.rank} of ${face.suit}`}>
      {content}
    </div>
  );
}
