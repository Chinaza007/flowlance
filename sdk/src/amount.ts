/** Convert a decimal string such as `"12.5"` to a token's smallest unit. */
export function parseAmount(value: string, decimals = 7): bigint {
  const match = /^(\d+)(?:\.(\d+))?$/.exec(value);
  if (!match) throw new RangeError(`Invalid amount: "${value}"`);
  const [, whole = "", fraction = ""] = match;
  if (fraction.length > decimals) {
    throw new RangeError(`"${value}" has more than ${decimals} decimal places`);
  }
  return BigInt(whole + fraction.padEnd(decimals, "0"));
}

/** Convert an amount in a token's smallest unit to a decimal string. */
export function formatAmount(amount: bigint, decimals = 7): string {
  const digits = (amount < 0n ? -amount : amount).toString().padStart(decimals + 1, "0");
  const split = digits.length - decimals;
  const fraction = digits.slice(split).replace(/0+$/, "");
  return `${amount < 0n ? "-" : ""}${digits.slice(0, split)}${fraction && `.${fraction}`}`;
}
