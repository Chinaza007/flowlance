"use client";

import { shorten } from "@/lib/explorer";
import { useWallet } from "./wallet";

export function WalletButton() {
  const { address, connecting, connect, disconnect } = useWallet();
  if (address) {
    return (
      <button className="quiet" onClick={disconnect} title={`Disconnect ${address}`}>
        {shorten(address)} · Disconnect
      </button>
    );
  }
  return (
    <button className="quiet" onClick={connect} disabled={connecting}>
      {connecting ? "Connecting…" : "Connect wallet"}
    </button>
  );
}

/** Says why the wallet can't be used yet, if there's a reason. */
export function WalletProblem() {
  const { wrongNetwork, problem } = useWallet();
  if (wrongNetwork) {
    return (
      <p className="bad" role="alert">
        Freighter is on a different network. Switch it to Testnet to continue.
      </p>
    );
  }
  if (problem === "not-installed") {
    return (
      <p className="bad" role="alert">
        You need the Freighter wallet. <a href="https://www.freighter.app/">Install it</a>, then
        reload this page.
      </p>
    );
  }
  if (problem) {
    return (
      <p className="bad" role="alert">
        {problem === "declined"
          ? "Freighter wasn't connected. Approve the request to continue."
          : "We couldn't connect to Freighter. Make sure it's unlocked and try again."}
      </p>
    );
  }
  return null;
}
