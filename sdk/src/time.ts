export function toTimestamp(date: Date): bigint {
  const ms = date.getTime();
  if (Number.isNaN(ms)) throw new RangeError("Invalid date");
  return BigInt(Math.floor(ms / 1000));
}

export function fromTimestamp(seconds: bigint): Date {
  return new Date(Number(seconds) * 1000);
}
