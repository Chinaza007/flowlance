import type { Metadata } from "next";
import Link from "next/link";
import type { ReactNode } from "react";
import { WalletButton } from "@/components/wallet-button";
import { WalletProvider } from "@/components/wallet";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "Flowlance", template: "%s · Flowlance" },
  description: "Request and send payments on Stellar.",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <WalletProvider>
          <header>
            <Link href="/" className="logo">
              Flowlance
            </Link>
            <span className="badge">Testnet</span>
            <WalletButton />
          </header>
          <main>{children}</main>
          <footer>
            Runs on Stellar testnet, so no real money is used.{" "}
            <a href="https://github.com/flowlancenaija/flowlance">Source code</a>
          </footer>
        </WalletProvider>
      </body>
    </html>
  );
}
