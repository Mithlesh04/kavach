import type { Metadata } from "next";
import Link from "next/link";
import { NotFoundPages } from "@/components/not-found-pages";
import { SearchButton } from "@/components/search-button";
import { SiteFooter } from "@/components/site-footer";
import { visibleNodes } from "@/lib/site";

// The page a static host serves for an address that has none (out/404.html).
// It names the pages near the one asked for, and offers search.

export const metadata: Metadata = {
  title: "Page not found",
  robots: { index: false, follow: true },
};

export default function NotFound() {
  const pages = visibleNodes().map((n) => ({ href: n.href, title: n.sub ? `${n.page.title}: ${n.title}` : n.title }));
  return (
    <div className="flex min-h-screen flex-col">
      <main className="mx-auto flex w-full max-w-[720px] flex-1 flex-col gap-5 px-7 py-16 max-sm:px-4">
        <h1 className="m-0 text-[32px] font-extrabold tracking-tight">This page isn&apos;t here</h1>
        <p className="m-0 text-muted">The address may have a typo, or the page may have moved.</p>
        <NotFoundPages pages={pages} />
        <div className="flex flex-wrap items-center gap-4">
          <SearchButton />
          <Link href="/docs/start/kavach-home/">Kavach Home</Link>
          <Link href="/">The home page</Link>
        </div>
      </main>
      <SiteFooter />
    </div>
  );
}
