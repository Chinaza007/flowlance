import { CreateLink } from "@/components/create-link";

export default function Home() {
  return (
    <>
      <h1>Request a payment</h1>
      <p className="intro">
        Create a link and send it to whoever owes you. They pay it from their Stellar wallet, and
        the money goes straight to yours.
      </p>
      <CreateLink />
    </>
  );
}
