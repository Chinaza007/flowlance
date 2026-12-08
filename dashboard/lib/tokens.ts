/**
 * Tokens this app will show and pay. Anyone can create a token and call it "USDC", so a
 * link's token is looked up here by contract ID instead of trusting the name it gives itself.
 */
export const TOKENS = [
  { symbol: "XLM", id: "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC", decimals: 7 },
  // Circle's testnet USDC.
  { symbol: "USDC", id: "CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA", decimals: 7 },
] as const;

export const findToken = (id: string) => TOKENS.find((token) => token.id === id);
