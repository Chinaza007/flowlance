"use client";

import { useState } from "react";
import { explain, isAccountMissing } from "@/lib/errors";
import { useWallet } from "./wallet";

/** Explains an error, and offers free test XLM if the account needs it. */
export function Failure({ error }: { error: unknown }) {
  const { address } = useWallet();
  return (
    <>
      <p className="bad" role="alert">
        {explain(error)}
      </p>
      {isAccountMissing(error) && address && <FundButton address={address} />}
    </>
  );
}

function FundButton({ address }: { address: string }) {
  const [state, setState] = useState<"idle" | "busy" | "done" | "failed">("idle");

  const fund = async () => {
    setState("busy");
    try {
      const response = await fetch(`https://friendbot.stellar.org?addr=${address}`);
      setState(response.ok ? "done" : "failed");
    } catch {
      setState("failed");
    }
  };

  if (state === "done") return <p className="good">Test XLM added. You can try again now.</p>;
  return (
    <>
      <button className="quiet" onClick={fund} disabled={state === "busy"}>
        {state === "busy" ? "Adding test XLM…" : "Add free test XLM"}
      </button>
      {state === "failed" && (
        <p className="bad" role="alert">
          That didn&apos;t work. Your account may already have test XLM.
        </p>
      )}
    </>
  );
}
