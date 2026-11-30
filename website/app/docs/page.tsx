import type { Metadata } from "next";
import Link from "next/link";

// People type /docs/, but the docs start at Kavach Home. A static site has
// no server to redirect, so this page sends the browser on at once, and
// shows a link for one that doesn't follow the refresh.

const HOME = "/docs/start/kavach-home/";
const base = process.env.NEXT_PUBLIC_BASE_PATH ?? "";

export const metadata: Metadata = {
  title: "Docs",
  description: "The Kavach docs start at Kavach Home.",
  alternates: { canonical: HOME },
  robots: { index: false, follow: true },
};

export default function DocsIndex() {
  return (
    <main className="mx-auto w-full max-w-[720px] px-7 py-16 max-sm:px-4">
      <meta httpEquiv="refresh" content={`0; url=${base}${HOME}`} />
      <p className="text-muted">
        The docs start at <Link href={HOME}>Kavach Home</Link>.
      </p>
    </main>
  );
}
