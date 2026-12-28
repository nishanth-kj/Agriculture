import { notFound } from "next/navigation";

/** Unknown addresses under a language show that language's not-found page. */
export default function UnknownPage() {
  notFound();
}
