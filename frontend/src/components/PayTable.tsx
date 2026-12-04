import { HAND_NAMES, PAY_TABLE, type HandRank } from "../lib/cards";

export function PayTable({ highlight }: { highlight?: HandRank }) {
  return (
    <section className="panel">
      <h2>Pay table</h2>
      <table className="paytable">
        <thead>
          <tr>
            <th scope="col">Hand</th>
            <th scope="col">Pays ×bet</th>
          </tr>
        </thead>
        <tbody>
          {PAY_TABLE.map(({ rank, multiplier, maxBet }) => (
            <tr key={rank} className={highlight === rank ? "paytable__hit" : undefined}>
              <td>{HAND_NAMES[rank]}</td>
              <td>
                {multiplier}
                {maxBet && <small> ({maxBet} at max bet)</small>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
