export const explorerUrl = (type: "tx" | "account" | "contract", id: string) =>
  `https://stellar.expert/explorer/testnet/${type}/${id}`;

export const shorten = (address: string) => `${address.slice(0, 6)}…${address.slice(-6)}`;
