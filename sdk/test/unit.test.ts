import { Keypair, xdr } from "@stellar/stellar-sdk";
import { Spec } from "@stellar/stellar-sdk/contract";
import { describe, expect, it } from "vitest";
import { parseSimulationError } from "../src/errors.js";
import { FlowlanceClient, formatAmount, parseAmount, TESTNET } from "../src/index.js";
import { intervalSeconds } from "../src/recurring.js";
import { specs } from "../src/specs.js";
import { toShares } from "../src/split.js";
import failures from "./failures.json" with { type: "json" };

const address = Keypair.random().publicKey();

describe("amounts", () => {
  it.each([
    ["1", 10_000_000n],
    ["0.5", 5_000_000n],
    ["12.3456789", 123_456_789n],
    ["0", 0n],
  ])("converts %s both ways", (text, units) => {
    expect(parseAmount(text)).toBe(units);
    expect(formatAmount(units)).toBe(text);
  });

  it("handles other decimals and negatives", () => {
    expect(parseAmount("1.5", 2)).toBe(150n);
    expect(formatAmount(150n, 2)).toBe("1.5");
    expect(formatAmount(150n, 0)).toBe("150");
    expect(formatAmount(-5_000_000n)).toBe("-0.5");
  });

  it.each(["", "abc", "-1", "1.", ".5", "1e3", "1,000", "0.12345678"])("rejects %j", (text) => {
    expect(() => parseAmount(text)).toThrow(RangeError);
  });
});

describe("intervals", () => {
  it("accepts names and seconds", () => {
    expect(intervalSeconds("weekly")).toBe(604_800);
    expect(intervalSeconds(60)).toBe(60);
  });

  it.each([0, -1, 1.5, NaN])("rejects %d", (seconds) => {
    expect(() => intervalSeconds(seconds)).toThrow(RangeError);
  });
});

describe("split recipients", () => {
  const percentages = (...percents: number[]) =>
    toShares({
      mode: "percentage",
      recipients: percents.map((percent) => ({ address, percent })),
    });

  it("converts percentages to basis points", () => {
    expect(percentages(60, 27.5, 12.5).map((r) => r.share)).toEqual([6_000n, 2_750n, 1_250n]);
    expect(percentages(33.33, 33.33, 33.34).map((r) => r.share)).toEqual([3_333n, 3_333n, 3_334n]);
  });

  it("rejects bad percentages", () => {
    expect(() => percentages(50, 49)).toThrow("add up to 100");
    expect(() => percentages(100, 0)).toThrow("positive");
    expect(() => percentages(33.333, 66.667)).toThrow("two decimal places");
    expect(() => percentages(NaN)).toThrow("positive");
  });

  it("rejects bad recipient counts and amounts", () => {
    expect(() => percentages()).toThrow("1 to 20");
    expect(() => percentages(...Array<number>(21).fill(1))).toThrow("1 to 20");
    expect(() => toShares({ mode: "fixed", recipients: [{ address, amount: 0n }] })).toThrow(
      "greater than zero",
    );
  });
});

describe("errors", () => {
  // Captured from failed testnet simulations of PaymentLinks.pay().
  const parse = (failure: { error: string; events: string[] }, names: [number, string][]) =>
    parseSimulationError(
      failure.error,
      failure.events.map((event) => xdr.DiagnosticEvent.fromXdr(event, "base64")),
      TESTNET.contractIds.paymentLink,
      new Map(names),
    );

  it("names our own errors", () => {
    expect(parse(failures.ownFailure, [[6, "Cancelled"]]).code).toBe("Cancelled");
  });

  it("does not mistake a token's error for ours", () => {
    const parsed = parse(failures.tokenFailure, [[10, "OurErrorTen"]]);
    expect(parsed.code).toBe("TokenError");
    expect(parsed.message).toContain("resulting balance is not within the allowed range");
  });

  it("passes through anything else", () => {
    expect(parse({ error: "boom", events: [] }, [])).toMatchObject({
      code: "SimulationFailed",
      message: "boom",
    });
  });
});

describe("client", () => {
  it("needs a signer to write", async () => {
    const client = new FlowlanceClient({ network: "testnet" });
    await expect(client.recurring.charge(1n)).rejects.toMatchObject({ code: "NoSigner" });
    await expect(client.paymentLink.pay(1n)).rejects.toMatchObject({ code: "NoSigner" });
  });

  it("has specs with the functions it calls", () => {
    const functions = (spec: string) =>
      new Spec(spec)
        .funcs()
        .map((f) => f.name.toString())
        .sort();
    expect(functions(specs.recurring)).toEqual(["cancel", "charge", "create", "get", "is_due"]);
    expect(functions(specs.split)).toEqual(["create", "execute", "get"]);
    expect(functions(specs.paymentLink)).toEqual(["cancel", "create", "get", "pay"]);
  });
});
