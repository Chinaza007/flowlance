"use client";

import { FlowlanceClient, TESTNET } from "@flowlance/sdk";
import {
  getNetwork,
  isConnected,
  requestAccess,
  signTransaction,
  WatchWalletChanges,
} from "@stellar/freighter-api";
import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { DeclinedError } from "@/lib/errors";

type Problem = "not-installed" | "declined" | "failed";

interface Wallet {
  address?: string;
  /** A client that signs with the wallet. Absent unless it's connected and on testnet. */
  flowlance?: FlowlanceClient;
  wrongNetwork: boolean;
  connecting: boolean;
  problem?: Problem;
  connect: () => Promise<void>;
  disconnect: () => void;
}

const WalletContext = createContext<Wallet | undefined>(undefined);

export function useWallet(): Wallet {
  const wallet = useContext(WalletContext);
  if (!wallet) throw new Error("useWallet needs a WalletProvider");
  return wallet;
}

export function WalletProvider({ children }: { children: ReactNode }) {
  const [account, setAccount] = useState<{ address: string; networkPassphrase: string }>();
  const [connecting, setConnecting] = useState(false);
  const [problem, setProblem] = useState<Problem>();
  const connected = account !== undefined;

  // Follow along when someone switches account or network in Freighter.
  useEffect(() => {
    if (!connected) return;
    const watcher = new WatchWalletChanges(2000);
    watcher.watch(({ address, networkPassphrase, error }) => {
      // A slow reply from Freighter looks like an empty address, so don't disconnect for that.
      if (!error && address) setAccount({ address, networkPassphrase });
    });
    return () => watcher.stop();
  }, [connected]);

  const wallet = useMemo<Wallet>(() => {
    const address = account?.address;
    const onTestnet = account?.networkPassphrase === TESTNET.networkPassphrase;

    const connect = async () => {
      setConnecting(true);
      setProblem(undefined);
      try {
        if (!(await isConnected()).isConnected) return setProblem("not-installed");
        const access = await requestAccess();
        if (access.error || !access.address) return setProblem("declined");
        const network = await getNetwork();
        if (network.error) return setProblem("failed");
        setAccount({
          address: access.address,
          networkPassphrase: network.networkPassphrase,
        });
      } catch {
        setProblem("failed");
      } finally {
        setConnecting(false);
      }
    };

    const sign: typeof signTransaction = async (xdr, options) => {
      const result = await signTransaction(xdr, options);
      // Freighter uses code -4 when someone declines.
      if (result.error?.code === -4) throw new DeclinedError();
      return result;
    };

    return {
      ...(address && { address }),
      ...(address &&
        onTestnet && {
          flowlance: new FlowlanceClient({
            network: "testnet",
            publicKey: address,
            signTransaction: (xdr, options) => sign(xdr, { ...options, address }),
          }),
        }),
      wrongNetwork: connected && !onTestnet,
      connecting,
      ...(problem && { problem }),
      connect,
      disconnect: () => setAccount(undefined),
    };
  }, [account, connected, connecting, problem]);

  return <WalletContext value={wallet}>{children}</WalletContext>;
}
