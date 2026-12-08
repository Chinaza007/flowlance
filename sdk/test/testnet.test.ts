// Runs against the live testnet deployment with throwaway accounts: npm run test:testnet
import { Asset, Keypair } from "@stellar/stellar-sdk";
import { beforeAll, describe, expect, it } from "vitest";
import { FlowlanceClient, parseAmount, TESTNET } from "../src/index.js";

// The contract for XLM, which friendbot accounts already hold.
const token = Asset.native().contractId(TESTNET.networkPassphrase);

const connect = (keypair: Keypair) =>
  new FlowlanceClient({
    network: "testnet",
    publicKey: keypair.publicKey(),
    signTransaction: keypair,
  });

const alice = Keypair.random();
const bob = Keypair.random();
const carol = Keypair.random();
const asAlice = connect(alice);
const asBob = connect(bob);

async function balance(account: Keypair): Promise<bigint> {
  const response = await fetch(
    `https://horizon-testnet.stellar.org/accounts/${account.publicKey()}`,
  );
  const { balances } = (await response.json()) as { balances: { balance: string }[] };
  return parseAmount(balances[0]!.balance);
}

beforeAll(async () => {
  for (const account of [alice, bob, carol]) {
    const response = await fetch(`https://friendbot.stellar.org?addr=${account.publicKey()}`);
    if (!response.ok) throw new Error(`Friendbot failed: ${await response.text()}`);
  }
}, 120_000);

// Retried because the public testnet endpoints sometimes time out.
describe("testnet", { timeout: 180_000, retry: 2 }, () => {
  it("collects and cancels a recurring payment", async () => {
    const { id } = await asAlice.recurring.create({
      recipient: carol.publicKey(),
      token,
      amount: parseAmount("10"),
      interval: "monthly",
    });
    expect(await asAlice.recurring.get(id)).toMatchObject({
      subscriber: alice.publicKey(),
      recipient: carol.publicKey(),
      token,
      amount: parseAmount("10"),
      interval: 2_592_000,
      active: true,
    });
    expect(await asBob.recurring.isDue(id)).toBe(true);

    // Nothing can be collected until Alice allows it.
    await expect(asBob.recurring.charge(id)).rejects.toMatchObject({ code: "TokenError" });
    await asAlice.recurring.approve({ token, amount: parseAmount("25"), expiresInDays: 30 });

    const before = await balance(carol);
    await asBob.recurring.charge(id);
    expect((await balance(carol)) - before).toBe(parseAmount("10"));
    expect(await asBob.recurring.allowance(token, alice.publicKey())).toBe(parseAmount("15"));
    await expect(asBob.recurring.charge(id)).rejects.toMatchObject({ code: "NotDue" });

    await expect(asBob.recurring.cancel(id)).rejects.toThrow();
    await asAlice.recurring.cancel(id);
    expect((await asAlice.recurring.get(id)).active).toBe(false);
    await expect(asBob.recurring.charge(id)).rejects.toMatchObject({ code: "AlreadyCancelled" });
  });

  it("pays a split", async () => {
    const recipients = [
      { address: bob.publicKey(), percent: 62.5 },
      { address: carol.publicKey(), percent: 37.5 },
    ];
    const { id } = await asAlice.split.create({ mode: "percentage", recipients });
    expect(await asAlice.split.get(id)).toMatchObject({ mode: "percentage", recipients });

    const before = await Promise.all([balance(bob), balance(carol)]);
    const payment = { token, totalAmount: parseAmount("100") };
    await asAlice.split.execute(id, payment);
    const after = await Promise.all([balance(bob), balance(carol)]);
    expect(after[0]! - before[0]!).toBe(parseAmount("62.5"));
    expect(after[1]! - before[1]!).toBe(parseAmount("37.5"));

    await expect(asAlice.split.execute(id, payment)).rejects.toMatchObject({
      code: "AlreadyExecuted",
    });
  });

  it("pays a payment link", async () => {
    const expiresAt = new Date(Math.floor(Date.now() / 1000 + 3600) * 1000);
    const { id } = await asAlice.paymentLink.create({
      recipient: carol.publicKey(),
      token,
      amount: parseAmount("5"),
      memo: "Invoice #1042",
      expiresAt,
    });
    expect(await asBob.paymentLink.get(id)).toMatchObject({
      memo: "Invoice #1042",
      expiresAt,
      status: "active",
    });

    const before = await balance(carol);
    await asBob.paymentLink.pay(id);
    expect((await balance(carol)) - before).toBe(parseAmount("5"));
    expect((await asBob.paymentLink.get(id)).status).toBe("paid");
    await expect(asBob.paymentLink.pay(id)).rejects.toMatchObject({ code: "AlreadyPaid" });
  });

  it("reads without a funded account", async () => {
    const unfunded = connect(Keypair.random());
    expect((await unfunded.split.get(1n)).id).toBe(1n);
  });

  it("explains failed payments", async () => {
    const { id: tooMuch } = await asAlice.paymentLink.create({
      token,
      amount: parseAmount("1000000"),
    });
    await expect(asBob.paymentLink.pay(tooMuch)).rejects.toMatchObject({
      code: "TokenError",
      message: expect.stringContaining("balance is not within the allowed range"),
    });

    await expect(asBob.paymentLink.get(999_999n)).rejects.toMatchObject({ code: "NotFound" });
  });
});
