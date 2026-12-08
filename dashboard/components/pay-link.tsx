"use client";

import { FlowlanceClient, FlowlanceError, formatAmount, type PaymentLink } from "@flowlance/sdk";
import { useCallback, useEffect, useState } from "react";
import { explorerUrl, shorten } from "@/lib/explorer";
import { findToken } from "@/lib/tokens";
import { Failure } from "./failure";
import { useWallet } from "./wallet";
import { WalletProblem } from "./wallet-button";

const MAX_ID = 2n ** 64n - 1n;
const reader = new FlowlanceClient({ network: "testnet" });

function parseId(text: string): bigint | undefined {
  if (!/^\d{1,20}$/.test(text)) return undefined;
  const id = BigInt(text);
  return id <= MAX_ID ? id : undefined;
}

export function PayLink({ id: text }: { id: string }) {
  const id = parseId(text);
  const [link, setLink] = useState<PaymentLink>();
  const [error, setError] = useState<unknown>();

  const load = useCallback(async () => {
    if (id === undefined) return;
    try {
      setLink(await reader.paymentLink.get(id));
      setError(undefined);
    } catch (e) {
      setError(e);
    }
  }, [id]);

  useEffect(() => {
    void load();
  }, [load]);

  if (id === undefined || (error instanceof FlowlanceError && error.code === "NotFound")) {
    return (
      <>
        <h1>Link not found</h1>
        <p className="intro">Check that you have the whole link, or ask for a new one.</p>
      </>
    );
  }
  if (link) return <Details link={link} reload={load} />;
  if (error) {
    return (
      <>
        <h1>We couldn&apos;t load this link</h1>
        <div className="card">
          <Failure error={error} />
          <button onClick={load}>Try again</button>
        </div>
      </>
    );
  }
  return <p role="status">Loading payment request…</p>;
}

function Details({ link, reload }: { link: PaymentLink; reload: () => Promise<void> }) {
  const [hash, setHash] = useState<string>();
  const token = findToken(link.token);
  const status = hash ? "paid" : link.status;

  return (
    <>
      <h1>Payment request</h1>
      <p className="intro">Only pay people you know and trust.</p>
      <div className="card">
        <p className="amount">
          {token ? `${formatAmount(link.amount, token.decimals)} ${token.symbol}` : "Unknown token"}
        </p>
        <dl>
          {link.memo && (
            <>
              <dt>For</dt>
              <dd>{link.memo}</dd>
            </>
          )}
          <dt>Pay to</dt>
          <dd>
            <a href={explorerUrl("account", link.recipient)} title={link.recipient}>
              {shorten(link.recipient)}
            </a>
          </dd>
          <dt>Expires</dt>
          <dd>{link.expiresAt ? link.expiresAt.toLocaleString() : "Never"}</dd>
        </dl>

        {status === "paid" && (
          <p className="good" role="status">
            Paid{" "}
            {hash && (
              <a href={explorerUrl("tx", hash)} target="_blank" rel="noreferrer">
                View transaction
              </a>
            )}
          </p>
        )}
        {status === "expired" && <p className="bad">This link has expired. Ask for a new one.</p>}
        {status === "cancelled" && <p className="bad">This link was cancelled.</p>}
        {status === "active" &&
          (token ? (
            <PayButton id={link.id} onPaid={setHash} onFailed={reload} />
          ) : (
            <p className="bad">
              This link asks for a token we don&apos;t recognize, which could be a scam. You
              can&apos;t pay it here.
            </p>
          ))}
      </div>
    </>
  );
}

interface PayButtonProps {
  id: bigint;
  onPaid: (hash: string) => void;
  onFailed: () => Promise<void>;
}

function PayButton({ id, onPaid, onFailed }: PayButtonProps) {
  const { address, flowlance, connect, connecting } = useWallet();
  const [paying, setPaying] = useState(false);
  const [error, setError] = useState<unknown>();

  const pay = async () => {
    if (!flowlance) return;
    setPaying(true);
    setError(undefined);
    try {
      onPaid((await flowlance.paymentLink.pay(id)).hash);
    } catch (e) {
      setError(e);
      setPaying(false);
      // The payment may have gone through, or someone else may have paid.
      await onFailed();
    }
  };

  return (
    <>
      {address ? (
        <button onClick={pay} disabled={paying || !flowlance}>
          {paying ? "Confirm in Freighter…" : "Pay now"}
        </button>
      ) : (
        <button onClick={connect} disabled={connecting}>
          {connecting ? "Connecting…" : "Connect wallet to pay"}
        </button>
      )}
      <WalletProblem />
      {error !== undefined && <Failure error={error} />}
    </>
  );
}
