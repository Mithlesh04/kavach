"use client";

import Link from "next/link";
import { useEffect, useState, useSyncExternalStore } from "react";

type Page = { href: string; title: string };

/** The words of an address or a title: `/docs/errors/try-catch/` gives errors, try, catch. */
const words = (text: string) => text.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w.length > 2 && w !== "docs");

/**
 * The pages whose address shares the most words with the one that wasn't
 * found, best first: a typed address is usually close to a real one.
 */
function closest(missing: string, pages: Page[]): Page[] {
  const want = new Set(words(missing));
  if (!want.size) return [];
  const scored = pages.map((p) => {
    const have = words(`${p.href} ${p.title}`);
    const hits = [...want].filter((w) => have.some((h) => h === w || (Math.min(h.length, w.length) >= 4 && (h.startsWith(w) || w.startsWith(h))))).length;
    return { p, score: hits / want.size - p.href.length / 10_000 };
  });
  return scored.filter((s) => s.score >= 0.5).sort((a, b) => b.score - a.score).slice(0, 5).map((s) => s.p);
}

/** "Did you mean": pages near the address the reader typed. */
export function NotFoundPages() {
  // The address is known only in the browser; the page built ahead has none.
  const path = useSyncExternalStore(() => () => {}, () => window.location.pathname, () => "");
  // The list of pages comes from /pages.json, only here, so other pages stay small.
  const [pages, setPages] = useState<Page[]>([]);
  useEffect(() => {
    const base = process.env.NEXT_PUBLIC_BASE_PATH ?? "";
    fetch(`${base}/pages.json`)
      .then((r) => r.json() as Promise<{ pages: Page[] }>)
      .then((j) => setPages(j.pages))
      .catch(() => {});
  }, []);
  const near = closest(path, pages);
  if (!near.length) return null;
  return (
    <div className="flex flex-col gap-2">
      <p className="m-0 font-bold text-ink">Did you mean:</p>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        {near.map((p) => (
          <li key={p.href}>
            <Link href={p.href}>{p.title}</Link>
          </li>
        ))}
      </ul>
    </div>
  );
}
