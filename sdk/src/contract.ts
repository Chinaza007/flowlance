import type { xdr } from "@stellar/stellar-sdk";
import { Client, Spec } from "@stellar/stellar-sdk/contract";
import type {
  AssembledTransaction,
  MethodOptions,
  SignTransactionLike,
} from "@stellar/stellar-sdk/contract";
import { Api } from "@stellar/stellar-sdk/rpc";
import { FlowlanceError, parseSimulationError } from "./errors.js";

export interface Connection {
  rpcUrl: string;
  networkPassphrase: string;
  publicKey?: string;
  signTransaction?: SignTransactionLike;
}

/** A confirmed transaction. */
export interface TxResult {
  hash: string;
}

export class Contract {
  readonly #client: Client;

  constructor(
    spec: string | Spec,
    readonly id: string,
    readonly connection: Connection,
  ) {
    this.#client = new Client(typeof spec === "string" ? new Spec(spec) : spec, {
      ...connection,
      contractId: id,
    });
  }

  /** Connect to a token contract, loading its interface from the network. */
  static async token(id: string, connection: Connection): Promise<Contract> {
    const { spec } = await Client.from({ ...connection, contractId: id });
    return new Contract(spec, id, connection);
  }

  /** The connected account, required for anything that needs a signature. */
  get signer(): string {
    const { publicKey, signTransaction } = this.connection;
    if (!publicKey || !signTransaction) {
      throw new FlowlanceError("Pass publicKey and signTransaction to FlowlanceClient", "NoSigner");
    }
    return publicKey;
  }

  async latestLedger(): Promise<number> {
    return (await this.#client.options.server!.getLatestLedger()).sequence;
  }

  async read<T>(method: string, args: Record<string, unknown>): Promise<T> {
    // Without a public key, the account isn't looked up, so reads work before it is funded.
    const tx = await this.#simulate(method, args, { publicKey: undefined });
    return unwrap<T>(tx.result);
  }

  /** Send a transaction. `checkAuth` can throw to stop it before it is signed. */
  async write<T>(
    method: string,
    args: Record<string, unknown>,
    checkAuth?: (auth: xdr.SorobanAuthorizationEntry[]) => void,
  ): Promise<TxResult & { value: T }> {
    this.signer;
    const tx = await this.#simulate(method, args);
    checkAuth?.(tx.simulationData.result.auth);
    const sent = await tx.signAndSend();
    const hash = sent.sendTransactionResponse!.hash;
    if (sent.getTransactionResponse?.status !== Api.GetTransactionStatus.SUCCESS) {
      throw new FlowlanceError(`Transaction ${hash} failed`, "TransactionFailed", hash);
    }
    return { hash, value: unwrap<T>(sent.result) };
  }

  async #simulate(
    method: string,
    args: Record<string, unknown>,
    options?: MethodOptions,
  ): Promise<AssembledTransaction<unknown>> {
    const tx = await Client.invoke(this.#client, method, args, options);
    if (tx.simulation && Api.isSimulationError(tx.simulation)) {
      const names = new Map(
        this.#client.spec.errorCases().map((c) => [c.value, c.name.toString()]),
      );
      throw parseSimulationError(tx.simulation.error, tx.simulation.events, this.id, names);
    }
    return tx;
  }
}

/** Contract functions that can fail return a Rust-style result; plain ones don't. */
function unwrap<T>(result: unknown): T {
  if (result && typeof result === "object" && "unwrap" in result) {
    return (result as { unwrap(): T }).unwrap();
  }
  return result as T;
}
