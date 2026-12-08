import { Address, scValToNative } from "@stellar/stellar-sdk";
import type { xdr } from "@stellar/stellar-sdk";
import { FlowlanceError } from "./errors.js";

/** A contract call that a signature would allow. */
interface Call {
  contract: string;
  method: string;
  args: unknown[];
}

/**
 * Check that signing would allow one call, plus one other call made by it, and nothing else.
 *
 * A signature covers everything a contract goes on to call in the signer's name. Payment
 * links are made by strangers and can name any token contract, so a malicious one could
 * otherwise use the signature to move the payer's other tokens.
 */
export function checkAuth(
  auth: readonly xdr.SorobanAuthorizationEntry[],
  expected: { call: Call; subCall: Call },
): void {
  const safe = auth.every(
    ({ rootInvocation: root }) =>
      isCall(root, expected.call) &&
      root.subInvocations.length <= 1 &&
      root.subInvocations.every(
        (sub) => isCall(sub, expected.subCall) && sub.subInvocations.length === 0,
      ),
  );
  if (!safe || auth.length > 1) {
    throw new FlowlanceError(
      "Not signed: this would allow more than the payment itself. The token may be malicious.",
      "UnsafePayment",
    );
  }
}

function isCall(invocation: xdr.SorobanAuthorizedInvocation, expected: Call): boolean {
  if (invocation.function.type !== "sorobanAuthorizedFunctionTypeContractFn") return false;
  const { contractAddress, functionName, args } = invocation.function.contractFn;
  return (
    Address.fromScAddress(contractAddress).toString() === expected.contract &&
    functionName.toString() === expected.method &&
    args.length === expected.args.length &&
    args.every((arg, i) => scValToNative(arg) === expected.args[i])
  );
}
