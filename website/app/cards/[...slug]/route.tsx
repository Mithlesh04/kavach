import { ImageResponse } from "next/og";
import { Logo } from "@/components/logo";
import { lessons } from "@/content/lessons";
import { findNode } from "@/lib/nav";
import { CARD, SITE_URL, VERSION, visibleNodes } from "@/lib/site";

export const dynamic = "force-static";

// One link-preview card per page, drawn at build time: the page's part,
// its title and its lead. Its address is the page's own with `.png`
// (cards/agents/secrets.png), a real file a static host serves as
// image/png. The site's own card, for the home page, is kavach-card.png.

/** Pages that are no lesson, with their own words. */
const OTHERS: Record<string, { trail: string; title: string; lead: string }> = {
  benchmarks: { trail: "Speed", title: "Benchmarks", lead: "Whole programs against C++, Python, Go and C#, wins and losses, each with one command to reproduce it." },
  playground: { trail: "Try it", title: "Playground", lead: "Write a Kavach program: the real compiler checks it as you type, and runs it in your browser." },
};


export function generateStaticParams() {
  const keys = [...visibleNodes().map((n) => n.key), ...Object.keys(OTHERS)];
  return keys.map((key) => {
    const parts = key.split("/");
    return { slug: [...parts.slice(0, -1), `${parts.at(-1)}.png`] };
  });
}

function wordsOf(key: string) {
  const other = OTHERS[key];
  if (other) return other;
  const node = findNode(key);
  if (!node) throw new Error(`no card for ${key}: no such page`);
  const trail = `Part ${node.part.n} · ${node.part.title}${node.sub ? ` › ${node.page.title}` : ""}`;
  return { trail, title: node.title, lead: lessons[key]?.lead ?? "" };
}

/** At most `n` characters, cut at a word. */
function cut(text: string, n: number) {
  if (text.length <= n) return text;
  return `${text.slice(0, text.lastIndexOf(" ", n - 1))}…`;
}

export async function GET(_: Request, { params }: { params: Promise<{ slug: string[] }> }) {
  const { slug } = await params;
  const key = slug.join("/").replace(/\.png$/, "");
  const { trail, title, lead } = wordsOf(key);
  const big = title.length > 34 ? 60 : 76;
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          padding: "56px 64px",
          background: "#171412",
          color: "#f3efe7",
          fontFamily: "sans-serif",
          borderBottom: "14px solid #e6a23c",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 16 }}>
          <Logo size={48} color="#E6A23C" />
          <div style={{ fontSize: 36, fontWeight: 800 }}>Kavach</div>
          <div style={{ fontSize: 26, color: "#a39a8b", marginLeft: 8 }}>{trail}</div>
        </div>
        <div style={{ display: "flex", flexDirection: "column", gap: 26 }}>
          <div style={{ fontSize: big, fontWeight: 800, lineHeight: 1.08, letterSpacing: "-0.02em" }}>{cut(title, 70)}</div>
          <div style={{ fontSize: 33, lineHeight: 1.35, color: "#d8d1c4" }}>{cut(lead, 150)}</div>
        </div>
        <div style={{ display: "flex", justifyContent: "space-between", fontSize: 26, color: "#e6a23c" }}>
          <div>{SITE_URL.replace(/^https?:\/\//, "")}</div>
          <div style={{ color: "#a39a8b" }}>{`Kavach ${VERSION} · a language with limits for AI agents`}</div>
        </div>
      </div>
    ),
    { width: CARD.width, height: CARD.height },
  );
}
