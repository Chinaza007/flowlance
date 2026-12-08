import { FlowlanceError } from "@flowlance/sdk";

/** Thrown when someone declines to sign in their wallet. */
export class DeclinedError extends Error {}

/** The Stellar SDK's error for an account that isn't on the network, or couldn't be loaded. */
export const isAccountMissing = (error: unknown) =>
  error instanceof Error && error.message.startsWith("Account not found");

/** Explain an error in plain words. */
export function explain(error: unknown): string {
  if (error instanceof DeclinedError) return "You declined to sign, so nothing was sent.";
  if (isAccountMissing(error)) {
    return "We couldn't find your account on testnet. If it's new, add test XLM and try again.";
  }
  if (error instanceof FlowlanceError) {
    switch (error.code) {
      case "NotFound":
        return "This payment link doesn't exist.";
      case "AlreadyPaid":
        return "This link has already been paid.";
      case "Expired":
        return "This link has expired.";
      case "Cancelled":
        return "This link was cancelled.";
      case "UnsafePayment":
        return "We stopped this payment because it tried to do more than the link says. Nothing was sent.";
      case "TokenError":
        if (/balance/.test(error.message)) return "Your balance is too low for this payment.";
        if (/trustline/.test(error.message)) {
          return "You or the recipient hasn't added this token to their account yet.";
        }
    }
  }
  if (error instanceof Error && error.message.startsWith("Waited")) {
    return "This was sent but hasn't been confirmed yet. Reload the page in a minute to check.";
  }
  console.error(error);
  return "Something went wrong. Check your connection and try again.";
}
