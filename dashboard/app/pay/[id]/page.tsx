import type { Metadata } from "next";
import { PayLink } from "@/components/pay-link";

export const metadata: Metadata = {
  title: "Payment request",
  robots: { index: false },
};

export default async function PayPage({ params }: { params: Promise<{ id: string }> }) {
  return <PayLink id={(await params).id} />;
}
