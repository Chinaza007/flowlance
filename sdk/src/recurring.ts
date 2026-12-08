import { Contract, type Connection, type TxResult } from "./contract.js";
import { specs } from "./specs.js";
import { fromTimestamp, toTimestamp } from "./time.js";

const DAY = 86_400;
const LEDGERS_PER_DAY = 17_280;

const INTERVALS = { daily: DAY, weekly: 7 * DAY, monthly: 30 * DAY } as const;

/** A named interval, or a number of seconds. `"monthly"` means every 30 days. */
export type Interval = keyof typeof INTERVALS | number;

export interface Subscription {
  id: bigint;
  subscriber: string;
  recipient: string;
  token: string;
  /** Amount per payment, in the token's smallest unit. */
  amount: bigint;
  /** Seconds between payments. */
  interval: number;
  nextPayment: Date;
  active: boolean;
}

export interface CreateSubscription {
  recipient: string;
  /** Token contract ID. */
  token: string;
  /** Amount per payment, in the token's smallest unit. */
  amount: bigint;
  interval: Interval;
  /** When the first payment falls due. Defaults to now. */
  startDate?: Date;
}

export interface ApproveAllowance {
  /** Token contract ID. */
  token: string;
  /** The most that can be collected in total, in the token's smallest unit. */
  amount: bigint;
  /** Roughly how long the allowance lasts. The network caps this at about six months. */
  expiresInDays: number;
}

interface RawSubscription extends Omit<Subscription, "interval" | "nextPayment"> {
  interval: bigint;
  next_payment: bigint;
}

export class RecurringPayments {
  readonly #contract: Contract;

  constructor(contractId: string, connection: Connection) {
    this.#contract = new Contract(specs.recurring, contractId, connection);
  }

  /**
   * Let Flowlance collect up to `amount` of a token from the connected account.
   *
   * There is one allowance per token, shared by all of the account's subscriptions
   * in it. Approving again replaces the old allowance.
   */
  async approve({ token, amount, expiresInDays }: ApproveAllowance): Promise<TxResult> {
    const from = this.#contract.signer;
    const [contract, ledger] = await Promise.all([
      Contract.token(token, this.#contract.connection),
      this.#contract.latestLedger(),
    ]);
    const expiration = ledger + Math.floor(expiresInDays * LEDGERS_PER_DAY);
    const { hash } = await contract.write<void>("approve", {
      from,
      spender: this.#contract.id,
      amount,
      // Stellar Asset Contracts use the first name, the SEP-41 standard the second.
      expiration_ledger: expiration,
      live_until_ledger: expiration,
    });
    return { hash };
  }

  /** How much Flowlance can still collect from an account in a token. */
  async allowance(token: string, account: string): Promise<bigint> {
    const contract = await Contract.token(token, this.#contract.connection);
    return contract.read<bigint>("allowance", { from: account, spender: this.#contract.id });
  }

  /** Start a subscription paid by the connected account. */
  async create(params: CreateSubscription): Promise<TxResult & { id: bigint }> {
    const { hash, value } = await this.#contract.write<bigint>("create", {
      subscriber: this.#contract.signer,
      recipient: params.recipient,
      token: params.token,
      amount: params.amount,
      interval: BigInt(intervalSeconds(params.interval)),
      start_date: params.startDate ? toTimestamp(params.startDate) : 0n,
    });
    return { hash, id: value };
  }

  /** Collect a due payment. Any account can do this. */
  async charge(id: bigint): Promise<TxResult> {
    const { hash } = await this.#contract.write<void>("charge", { subscription_id: id });
    return { hash };
  }

  /** Cancel one of the connected account's subscriptions. */
  async cancel(id: bigint): Promise<TxResult> {
    const { hash } = await this.#contract.write<void>("cancel", { subscription_id: id });
    return { hash };
  }

  async get(id: bigint): Promise<Subscription> {
    const { interval, next_payment, ...rest } = await this.#contract.read<RawSubscription>("get", {
      subscription_id: id,
    });
    return { ...rest, interval: Number(interval), nextPayment: fromTimestamp(next_payment) };
  }

  /** Whether `charge` can be called now. */
  isDue(id: bigint): Promise<boolean> {
    return this.#contract.read<boolean>("is_due", { subscription_id: id });
  }
}

export function intervalSeconds(interval: Interval): number {
  const seconds = typeof interval === "number" ? interval : INTERVALS[interval];
  if (!Number.isSafeInteger(seconds) || seconds <= 0) {
    throw new RangeError("interval must be a positive whole number of seconds");
  }
  return seconds;
}
