# Flowlance dashboard

A web app for creating and paying [payment links](../contracts/README.md#payment-link) on Stellar testnet.

## Run it

You need Node.js 22.12 or newer. From this folder:

```bash
npm ci --prefix ../sdk
npm ci
npm run dev
```

Then open http://localhost:3000.

To create or pay a link, install the [Freighter](https://www.freighter.app/) wallet and switch it to Testnet. If your account is new, the app will offer you free test XLM.

After changing the SDK, run `npm run build` in `../sdk` to see the change here.

## Pages

| Page | What it does |
| --- | --- |
| `/` | Create a payment link |
| `/pay/<id>` | View and pay a link |

## Which tokens it accepts

Anyone can create a payment link in any token, including a fake or malicious one. The app only lets people pay in the tokens listed in [`lib/tokens.ts`](lib/tokens.ts), identified by contract ID. Only add tokens whose issuer you have checked.

## Host it

On [Vercel](https://vercel.com/), import this repository and set the root directory to `dashboard`. Elsewhere, run the commands above with `npm run build` and `npm start` in place of `npm run dev`. The whole repository is needed, as the app uses `../sdk`.
