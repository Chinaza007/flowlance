import { Contract, type Connection, type TxResult } from "./contract.js";
import { specs } from "./specs.js";

const MAX_RECIPIENTS = 20;

export interface PercentageRecipient {
  address: string;
  /** Share of the total, such as `60` or `12.5`. At most two decimal places. */
  percent: number;
}

export interface FixedRecipient {
  address: string;
  /** Amount, in the token's smallest unit. */
  amount: bigint;
}

export type SplitRecipients =
  | { mode: "percentage"; recipients: PercentageRecipient[] }
  | { mode: "fixed"; recipients: FixedRecipient[] };

export type SplitPlan = SplitRecipients & {
  id: bigint;
  creator: string;
  executed: boolean;
};

export interface ExecuteSplit {
  /** Token contract ID. */
  token: string;
  /** Total to pay out, in the token's smallest unit. */
  totalAmount: bigint;
}

interface RawRecipient {
  address: string;
  share: bigint;
}

interface RawPlan {
  id: bigint;
  creator: string;
  executed: boolean;
  mode: number;
  recipients: RawRecipient[];
}

const PERCENTAGE = 0;
const FIXED = 1;

export class SplitPayments {
  readonly #contract: Contract;

  constructor(contractId: string, connection: Connection) {
    this.#contract = new Contract(specs.split, contractId, connection);
  }

  /** Register a split that the connected account will pay. */
  async create(split: SplitRecipients): Promise<TxResult & { id: bigint }> {
    const { hash, value } = await this.#contract.write<bigint>("create", {
      creator: this.#contract.signer,
      recipients: toShares(split),
      mode: split.mode === "percentage" ? PERCENTAGE : FIXED,
    });
    return { hash, id: value };
  }

  /** Pay all recipients from the connected account. Each split can be paid once. */
  async execute(id: bigint, { token, totalAmount }: ExecuteSplit): Promise<TxResult> {
    const { hash } = await this.#contract.write<void>("execute", {
      split_id: id,
      token,
      total_amount: totalAmount,
    });
    return { hash };
  }

  async get(id: bigint): Promise<SplitPlan> {
    const plan = await this.#contract.read<RawPlan>("get", { split_id: id });
    const base = { id: plan.id, creator: plan.creator, executed: plan.executed };
    if (plan.mode === FIXED) {
      return {
        ...base,
        mode: "fixed",
        recipients: plan.recipients.map(({ address, share }) => ({ address, amount: share })),
      };
    }
    return {
      ...base,
      mode: "percentage",
      recipients: plan.recipients.map(({ address, share }) => ({
        address,
        percent: Number(share) / 100,
      })),
    };
  }
}

/** Check recipients and convert them to what the contract expects. */
export function toShares(split: SplitRecipients): RawRecipient[] {
  if (split.recipients.length === 0 || split.recipients.length > MAX_RECIPIENTS) {
    throw new RangeError(`A split needs 1 to ${MAX_RECIPIENTS} recipients`);
  }

  if (split.mode === "fixed") {
    return split.recipients.map(({ address, amount }) => {
      if (amount <= 0n) throw new RangeError("Amounts must be greater than zero");
      return { address, share: amount };
    });
  }

  const shares = split.recipients.map(({ address, percent }) => {
    const basisPoints = Math.round(percent * 100);
    if (!(basisPoints > 0) || Math.abs(basisPoints - percent * 100) > 1e-6) {
      throw new RangeError("Percentages must be positive, with at most two decimal places");
    }
    return { address, share: BigInt(basisPoints) };
  });
  if (shares.reduce((sum, { share }) => sum + share, 0n) !== 10_000n) {
    throw new RangeError("Percentages must add up to 100");
  }
  return shares;
}
