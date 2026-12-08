"use client";

import { parseAmount } from "@flowlance/sdk";
import { useState, type FormEvent } from "react";
import { TOKENS } from "@/lib/tokens";
import { Failure } from "./failure";
import { useWallet } from "./wallet";
import { WalletProblem } from "./wallet-button";

const MAX_MEMO_BYTES = 128;
const DAY_MS = 86_400_000;

export function CreateLink() {
  const { address, flowlance, connect, connecting } = useWallet();
  const [busy, setBusy] = useState(false);
  const [invalid, setInvalid] = useState<string>();
  const [error, setError] = useState<unknown>();
  const [url, setUrl] = useState<string>();

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!flowlance) return;

    const form = new FormData(event.currentTarget);
    const token = TOKENS.find(({ symbol }) => symbol === form.get("token"))!;
    const memo = String(form.get("memo")).trim();
    const days = Number(form.get("expiry"));
    setInvalid(undefined);
    setError(undefined);

    let amount: bigint;
    try {
      amount = parseAmount(String(form.get("amount")).trim(), token.decimals);
    } catch {
      return setInvalid("Enter an amount as a number, such as 12.50.");
    }
    if (amount === 0n) return setInvalid("Enter an amount greater than zero.");
    if (new TextEncoder().encode(memo).length > MAX_MEMO_BYTES) {
      return setInvalid("That description is too long.");
    }

    setBusy(true);
    try {
      const { id } = await flowlance.paymentLink.create({
        token: token.id,
        amount,
        memo,
        ...(days > 0 && { expiresAt: new Date(Date.now() + days * DAY_MS) }),
      });
      setUrl(`${window.location.origin}/pay/${id}`);
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };

  if (url) return <Created url={url} onDone={() => setUrl(undefined)} />;

  return (
    <form className="card" onSubmit={submit}>
      <div className="row">
        <label>
          Amount
          <input name="amount" inputMode="decimal" placeholder="0.00" required autoComplete="off" />
        </label>
        <label>
          Token
          <select name="token">
            {TOKENS.map(({ symbol }) => (
              <option key={symbol}>{symbol}</option>
            ))}
          </select>
        </label>
      </div>
      <label>
        What it&apos;s for (optional)
        <input name="memo" placeholder="Invoice #1042" maxLength={MAX_MEMO_BYTES} autoComplete="off" />
        <span className="muted">Anyone can see this.</span>
      </label>
      <label>
        Expires
        <select name="expiry" defaultValue="30">
          <option value="1">In 1 day</option>
          <option value="7">In 7 days</option>
          <option value="30">In 30 days</option>
          <option value="0">Never</option>
        </select>
      </label>
      {address ? (
        <button disabled={busy || !flowlance}>{busy ? "Confirm in Freighter…" : "Create link"}</button>
      ) : (
        <button type="button" onClick={connect} disabled={connecting}>
          {connecting ? "Connecting…" : "Connect wallet to continue"}
        </button>
      )}
      <WalletProblem />
      {invalid && (
        <p className="bad" role="alert">
          {invalid}
        </p>
      )}
      {error !== undefined && <Failure error={error} />}
    </form>
  );
}

function Created({ url, onDone }: { url: string; onDone: () => void }) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(url);
      setCopied(true);
    } catch {
      // The link is on screen, so it can still be copied by hand.
    }
  };

  return (
    <div className="card">
      <p className="good" role="status">
        Your link is ready
      </p>
      <input aria-label="Payment link" value={url} readOnly onFocus={(e) => e.target.select()} />
      <button onClick={copy}>{copied ? "Copied" : "Copy link"}</button>
      <a className="button quiet" href={url} target="_blank" rel="noreferrer">
        Open it
      </a>
      <button className="quiet" onClick={onDone}>
        Create another
      </button>
    </div>
  );
}
