import { scValToNative, StrKey } from "@stellar/stellar-sdk";
import type { xdr } from "@stellar/stellar-sdk";

/** A transaction that was rejected, by Flowlance or by a token it called. */
export class FlowlanceError extends Error {
  override name = "FlowlanceError";

  constructor(
    message: string,
    /** Error name, such as `"NotDue"`, or `"TokenError"` if the token rejected the transfer. */
    readonly code: string,
    /** Hash of the failed transaction, if it got as far as being submitted. */
    readonly hash?: string,
  ) {
    super(message);
  }
}

/**
 * Explain a failed simulation. An error number only means something for the contract
 * that raised it, and a token's numbers overlap with ours, so check whose error it is.
 */
export function parseSimulationError(
  error: string,
  events: readonly xdr.DiagnosticEvent[],
  contractId: string,
  errorNames: ReadonlyMap<number, string>,
): FlowlanceError {
  const number = /Error\(Contract, #(\d+)\)/.exec(error)?.[1];
  if (!number) return new FlowlanceError(error, "SimulationFailed");

  const origin = findOrigin(events);
  const name = errorNames.get(Number(number));
  if (name && (!origin || origin.contractId === contractId)) return new FlowlanceError(name, name);

  const reason = origin?.reason ? `${origin.reason} (error #${number})` : `error #${number}`;
  return new FlowlanceError(`Token rejected the transfer: ${reason}`, "TokenError");
}

/** The first error event comes from the contract that failed; later ones from its callers. */
function findOrigin(events: readonly xdr.DiagnosticEvent[]) {
  for (const { event } of events) {
    const { topics, data } = event.body.value;
    if (!event.contractId || !topics[0] || scValToNative(topics[0]) !== "error") continue;

    const details: unknown = scValToNative(data);
    const reason: unknown = Array.isArray(details) ? details[0] : details;
    return {
      contractId: StrKey.encodeContract(event.contractId.value),
      reason: typeof reason === "string" ? reason : undefined,
    };
  }
  return undefined;
}
