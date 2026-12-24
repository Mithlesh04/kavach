// What search engines and link previews read about one page: its own title,
// words and address. Next.js replaces a page's whole `openGraph`, so each
// one is written in full here, in one place.

import type { Metadata } from "next";
import { lessons } from "@/content/lessons";
import { findNode } from "./nav";
import { CARD, SITE_URL, visibleNodes } from "./site";

export const SITE_NAME = "Kavach (कवच)";
/** After a page's title: "Kavach" alone also names other things. */
export const TITLE_END = "Kavach language";

/** The site's keywords: every page has them, after its own. */
export const SITE_KEYWORDS = ["Kavach", "KavachLang", "Kavach programming language", "programming language", "compiled language", "AI agents", "capabilities"];

/** Page `key`'s own card (app/cards): its part, title and lead. */
const cardOf = (key: string) => `/cards/${key}.png`;

export function pageMeta(title: string, description: string, href: string, key: string, keywords?: string[]): Metadata {
  const url = `${SITE_URL}${href}`;
  const alt = `${title}: ${description}`;
  const images = [{ url: cardOf(key), width: CARD.width, height: CARD.height, type: "image/png", alt }];
  const preview = { title: `${title} · ${TITLE_END}`, description };
  return {
    title,
    description,
    ...(keywords ? { keywords } : {}),
    alternates: { canonical: url },
    openGraph: { type: "article", siteName: SITE_NAME, locale: "en", url, images, ...preview },
    twitter: { card: "summary_large_image", images, ...preview },
  };
}

/** The titles of more than one page, such as "Operators": those name their part too. */
let repeated: Set<string> | undefined;
function isRepeated(title: string): boolean {
  if (!repeated) {
    const pages = visibleNodes().filter((n) => !n.sub).map((n) => n.title);
    repeated = new Set(pages.filter((t, i) => pages.indexOf(t) !== i));
  }
  return repeated.has(title);
}

/**
 * Page `key`'s keywords: what it is about (its title, its page's and its
 * part's), each also with the language's name, as people search for
 * "Kavach capabilities". The site's own keywords (app/layout.tsx) come last.
 */
export function pageKeywords(key: string): string[] {
  const node = findNode(key);
  if (!node) return [...SITE_KEYWORDS];
  const topics = [node.sub?.title, node.page.title, node.part.title].filter((t): t is string => !!t);
  // Once each, whatever the case: "Capabilities" and "capabilities" are one keyword.
  const all = [...topics, ...topics.map((t) => `Kavach ${t}`), ...SITE_KEYWORDS];
  return all.filter((k, i) => all.findIndex((o) => o.toLowerCase() === k.toLowerCase()) === i);
}

export function lessonMeta(key: string): Metadata {
  const node = findNode(key);
  if (!node) return { title: "Docs" };
  const name = node.sub ? `${node.page.title}: ${node.title}` : node.title;
  const title = !node.sub && isRepeated(name) ? `${name} (${node.part.title})` : name;
  return pageMeta(title, lessons[key]?.lead ?? "", node.href, key, pageKeywords(key));
}
