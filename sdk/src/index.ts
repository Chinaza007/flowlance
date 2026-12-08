import type { SignTransactionLike } from "@stellar/stellar-sdk/contract";
import type { Connection } from "./contract.js";
import { PaymentLinks } from "./payment-link.js";
import { RecurringPayments } from "./recurring.js";
import { SplitPayments } from "./split.js";

export interface Network {
  rpcUrl: string;
  networkPassphrase: string;
  contractIds: { recurring: string; split: string; paymentLink: string };
}

/** Flowlance's public testnet deployment. Mainnet will follow an audit. */
export const TESTNET: Network = {
  rpcUrl: "https://soroban-testnet.stellar.org",
  networkPassphrase: "Test SDF Network ; September 2015",
  contractIds: {
    recurring: "CA5ZXVCV5TBP32YJEHNH6WIMAOZAA6S6IMTAAPKWUDWKQZAWQQMAYUPE",
    split: "CDX2GC4YJG6KZWJNUTXA6FDFADXJ6IGSX7IXZOCCF6OGAQPFQ4JTUDTQ",
    paymentLink: "CB3F372SVXJW2CPD7R2ED3KK5YETFO4LHJF3KB7OHUHUN2K7HVU36FVJ",
  },
};

export interface FlowlanceOptions {
  /** `"testnet"`, or the details of your own deployment. */
  network: "testnet" | Network;
  /** The connected account. Not needed for read-only use. */
  publicKey?: string;
  /** A `Keypair`, or a wallet's `signTransaction` function. Not needed for read-only use. */
  signTransaction?: SignTransactionLike;
}

export class FlowlanceClient {
  readonly recurring: RecurringPayments;
  readonly split: SplitPayments;
  readonly paymentLink: PaymentLinks;

  constructor({ network, publicKey, signTransaction }: FlowlanceOptions) {
    const { contractIds, ...endpoint } = network === "testnet" ? TESTNET : network;
    const connection: Connection = {
      ...endpoint,
      ...(publicKey && { publicKey }),
      ...(signTransaction && { signTransaction }),
    };
    this.recurring = new RecurringPayments(contractIds.recurring, connection);
    this.split = new SplitPayments(contractIds.split, connection);
    this.paymentLink = new PaymentLinks(contractIds.paymentLink, connection);
  }
}

export { formatAmount, parseAmount } from "./amount.js";
export { FlowlanceError } from "./errors.js";
export type { TxResult } from "./contract.js";
export type * from "./payment-link.js";
export type * from "./recurring.js";
export type * from "./split.js";
