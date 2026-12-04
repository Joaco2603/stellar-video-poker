import { PayTable } from "./components/PayTable";
import { PlayHistory } from "./components/PlayHistory";
import { Scoreboard } from "./components/Scoreboard";
import { Table } from "./components/Table";
import { TtlPanel } from "./components/TtlPanel";
import { useGame } from "./hooks/useGame";
import { useWallet } from "./hooks/useWallet";
import { CONTRACT_ID, STARTING_CREDITS } from "./lib/config";

const short = (address: string) => `${address.slice(0, 5)}…${address.slice(-5)}`;

export default function App() {
  const wallet = useWallet();
  const game = useGame(wallet.address);
  const credits = game.player?.credits ?? STARTING_CREDITS;

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <span className="brand__logo" aria-hidden>
            ♠
          </span>
          <div>
            <h1>Stellar Video Poker</h1>
            <p className="muted small">Jacks or Better · Soroban · Testnet</p>
          </div>
        </div>
        {wallet.address ? (
          <div className="wallet">
            <span className="wallet__address" title={wallet.address}>
              {short(wallet.address)}
            </span>
            <button type="button" className="btn btn--ghost" onClick={wallet.disconnect}>
              Disconnect
            </button>
          </div>
        ) : (
          <button
            type="button"
            className="btn btn--primary"
            disabled={wallet.connecting}
            onClick={wallet.connect}
          >
            {wallet.connecting ? "Connecting…" : "Connect Freighter"}
          </button>
        )}
      </header>

      {(wallet.error || game.error) && (
        <div className="alert" role="alert">
          {wallet.error ?? game.error}
        </div>
      )}

      <main className="layout">
        <div className="layout__main">
          {wallet.address ? (
            <>
              <Scoreboard
                player={game.player}
                global={game.global}
                best={game.best}
                address={wallet.address}
                claimable={game.claimable}
                busy={!!game.busy}
                onClaim={game.claim}
              />
              <Table
                phase={game.phase}
                hand={game.hand}
                lastPlay={game.lastPlay}
                holds={game.holds}
                credits={credits}
                busy={game.busy}
                latestLedger={game.ttl?.latestLedger}
                onToggleHold={game.toggleHold}
                onDeal={game.deal}
                onDraw={game.draw}
              />
              <PlayHistory plays={game.history} />
            </>
          ) : (
            <section className="panel welcome">
              <h2>How to play</h2>
              <ol>
                <li>Install Freighter, switch it to Testnet and fund your account with Friendbot.</li>
                <li>Connect your wallet: you start with {STARTING_CREDITS} free credits.</li>
                <li>Bet 1–5 credits and deal five cards.</li>
                <li>Tap the cards you want to hold, then draw to replace the rest.</li>
                <li>A pair of Jacks or better pays. A Royal Flush at max bet pays 800×!</li>
              </ol>
              <p className="muted">
                Every rule runs in the contract: shuffling, dealing, scoring and paying out. The
                frontend only shows what the chain says.
              </p>
            </section>
          )}
        </div>
        <aside className="layout__side">
          <PayTable highlight={game.lastPlay?.rank} />
          <TtlPanel snapshot={game.ttl} />
        </aside>
      </main>

      <footer className="footer muted small">
        Contract{" "}
        <a
          href={`https://stellar.expert/explorer/testnet/contract/${CONTRACT_ID}`}
          target="_blank"
          rel="noreferrer"
        >
          {short(CONTRACT_ID)}
        </a>{" "}
        on Stellar Testnet · credits are play money
      </footer>
    </div>
  );
}
