import { checkAuth } from "./auth.js";
import { Contract, type Connection, type TxResult } from "./contract.js";
import { specs } from "./specs.js";
import { fromTimestamp, toTimestamp } from "./time.js";

const STATUSES = ["active", "paid", "expired", "cancelled"] as const;

export type PaymentLinkStatus = (typeof STATUSES)[number];

export interface PaymentLink {
  id: bigint;
  creator: string;
  recipient: string;
  token: string;
  /** Amount due, in the token's smallest unit. */
  amount: bigint;
  memo: string;
  /** Absent if the link never expires. */
  expiresAt?: Date;
  status: PaymentLinkStatus;
}

export interface CreatePaymentLink {
  /** Who gets paid. Defaults to the connected account. */
  recipient?: string;
  /** Token contract ID. */
  token: string;
  /** Amount due, in the token's smallest unit. */
  amount: bigint;
  /** Up to 128 bytes. Stored publicly on-chain. */
  memo?: string;
  expiresAt?: Date;
}

interface RawLink extends Omit<PaymentLink, "expiresAt" | "status"> {
  expires_at: bigint;
  status: number;
}

export class PaymentLinks {
  readonly #contract: Contract;

  constructor(contractId: string, connection: Connection) {
    this.#contract = new Contract(specs.paymentLink, contractId, connection);
  }

  async create(params: CreatePaymentLink): Promise<TxResult & { id: bigint }> {
    const creator = this.#contract.signer;
    const { hash, value } = await this.#contract.write<bigint>("create", {
      creator,
      recipient: params.recipient ?? creator,
      token: params.token,
      amount: params.amount,
      memo: params.memo ?? "",
      expires_at: params.expiresAt ? toTimestamp(params.expiresAt) : 0n,
    });
    return { hash, id: value };
  }

  /**
   * Pay a link from the connected account.
   *
   * Fails with `UnsafePayment`, without signing, if the link's token tries to use the
   * signature for anything but this payment.
   */
  async pay(id: bigint): Promise<TxResult> {
    const contract = this.#contract.id;
    const payer = this.#contract.signer;
    const { token, recipient, amount } = await this.get(id);
    const { hash } = await this.#contract.write<void>("pay", { payer, link_id: id }, (auth) =>
      checkAuth(auth, {
        call: { contract, method: "pay", args: [payer, id] },
        subCall: { contract: token, method: "transfer", args: [payer, recipient, amount] },
      }),
    );
    return { hash };
  }

  /** Cancel an unpaid link created by the connected account. */
  async cancel(id: bigint): Promise<TxResult> {
    const { hash } = await this.#contract.write<void>("cancel", { link_id: id });
    return { hash };
  }

  async get(id: bigint): Promise<PaymentLink> {
    const { expires_at, status, ...rest } = await this.#contract.read<RawLink>("get", {
      link_id: id,
    });
    return {
      ...rest,
      status: STATUSES[status]!,
      ...(expires_at > 0n && { expiresAt: fromTimestamp(expires_at) }),
    };
  }
}
