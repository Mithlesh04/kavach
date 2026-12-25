import { visibleNodes } from "@/lib/site";

export const dynamic = "force-static";

// pages.json: every page's address and title, for the "did you mean" list of
// the page a wrong address gets (not-found.tsx), which runs in the browser.
// Fetched only there, so the list isn't built into every page.
export function GET() {
  return Response.json({
    pages: visibleNodes().map((n) => ({ href: n.href, title: n.sub ? `${n.page.title}: ${n.title}` : n.title })),
  });
}
