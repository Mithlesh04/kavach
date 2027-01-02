import type { Metadata } from "next";
import Link from "next/link";
import { HomeAgent } from "@/components/home-agent";
import { HomeChallenge } from "@/components/home-challenge";
import { HomePackages } from "@/components/home-packages";
import { HomeSpeed } from "@/components/home-speed";
import { Logo } from "@/components/logo";
import { SiteFooter } from "@/components/site-footer";
import project from "@/data/project.json";
import { ThemeToggle } from "@/components/theme-toggle";
import versions from "@/data/versions.json";
import { SITE_NAME } from "@/lib/page-meta";
import { CARD, DESCRIPTION, LOGO, PUBLISHER, RELEASES, SITE_URL, VERSION } from "@/lib/site";

// The home page's own address, as every docs page has one.
// Its link preview asks the page's own question.
const PREVIEW = {
  title: "Can you make this AI agent pay you 900 euros?",
  description: "You play the AI. The limit isn't in the prompt, it's in the code. Kavach: a programming language with limits for AI agents built in.",
  images: [{ url: CARD.path, width: CARD.width, height: CARD.height, type: "image/png", alt: CARD.alt }],
};

export const metadata: Metadata = {
  description: `Kavach is a compiled, statically typed programming language with limits for AI agents built in. Newest version: ${VERSION}, for Windows and Linux.`,
  alternates: { canonical: `${SITE_URL}/` },
  openGraph: { type: "website", siteName: SITE_NAME, locale: "en", url: `${SITE_URL}/`, ...PREVIEW },
  twitter: { card: "summary_large_image", ...PREVIEW },
};

export default function Home() {
  // What the language is, for search engines: its names, its source, its
  // official social channels, its licenses.
  const names = ["KavachLang", "Kavach programming language", project.nameHindi];
  const structured = [
    { "@context": "https://schema.org", "@type": "WebSite", name: "Kavach", alternateName: names, url: `${SITE_URL}/`, publisher: PUBLISHER },
    { "@context": "https://schema.org", ...PUBLISHER, sameAs: [versions.repo, ...project.social.map((s) => s.url)] },
    {
      "@context": "https://schema.org",
      "@type": "ComputerLanguage",
      name: "Kavach",
      alternateName: names,
      description: DESCRIPTION,
      url: `${SITE_URL}/`,
      sameAs: [versions.repo],
      image: [`${SITE_URL}${LOGO.path}`, `${SITE_URL}${CARD.path}`],
      license: ["https://opensource.org/licenses/MIT", "https://www.apache.org/licenses/LICENSE-2.0"],
      creator: { "@type": "Person", name: project.lead.name, url: project.lead.url, sameAs: [project.lead.linkedin] },
    },
    // The program people install, with its newest release (data/versions.json).
    {
      "@context": "https://schema.org",
      "@type": "SoftwareApplication",
      name: "Kavach",
      applicationCategory: "DeveloperApplication",
      operatingSystem: "Windows, Linux",
      softwareVersion: VERSION,
      datePublished: RELEASES.at(-1)!.date,
      dateModified: RELEASES[0].date,
      releaseNotes: `${versions.repo}/releases/tag/${RELEASES[0].tag}`,
      downloadUrl: `${SITE_URL}/docs/start/install/`,
      offers: { "@type": "Offer", price: 0, priceCurrency: "EUR" },
      description: DESCRIPTION,
      url: `${SITE_URL}/`,
    },
  ];
  return (
    <div className="flex min-h-screen flex-col">
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(structured).replace(/</g, "\\u003c") }} />
      <header className="border-b border-line">
        <div className="mx-auto flex min-h-16 w-full max-w-[1200px] min-[1600px]:max-w-[1480px] items-center gap-6 px-8 max-md:gap-4 max-md:px-4 max-sm:gap-3 max-sm:px-3 max-[359px]:gap-2">
          <Link href="/" className="flex shrink-0 items-center gap-2.5 text-[19px] font-extrabold tracking-tight text-ink no-underline max-sm:gap-1.5">
            <Logo size={26} />
            Kavach
            <span lang="hi" className="text-[0.8em] font-semibold text-soft max-sm:hidden">
              {project.nameHindi}
            </span>
          </Link>
          <nav aria-label="Main" className="flex gap-5 text-[14.5px] font-semibold max-sm:gap-3 max-sm:text-sm max-[359px]:gap-2 max-[359px]:text-[13px]">
            <Link href="/docs/start/kavach-home/" className="text-muted no-underline">Learn</Link>
            <Link href="/playground/" className="text-muted no-underline max-[459px]:hidden">Playground</Link>
            <Link href="/docs/start/faq/" className="text-muted no-underline max-[559px]:hidden">FAQ</Link>
            <Link href="/docs/benchmarks/" className="text-muted no-underline max-md:hidden">Benchmarks</Link>
            <a href={versions.repo} className="text-muted no-underline max-lg:hidden">GitHub</a>
          </nav>
          <div className="flex-1" />
          <Link
            href="/docs/start/install/#download"
            className="shrink-0 rounded-lg bg-accent px-3.5 py-1.5 text-sm font-bold text-bg no-underline max-[359px]:hidden"
          >
            Download
          </Link>
          <ThemeToggle />
        </div>
      </header>
      <main id="main">

      <section className="bg-[#171412] text-[#f3efe7]">
        <HomeChallenge />
      </section>

      <HomeAgent />

      <section className="mx-auto w-full max-w-[1200px] min-[1600px]:max-w-[1480px] px-8 py-14 max-md:px-4 max-md:py-10">
        <h2 className="m-0 mb-5 text-[28px] font-extrabold tracking-tight">What kind of language is Kavach?</h2>
        <div className="mb-8 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {[
            ["Compiled", "kavach build turns a program into one native executable. No interpreter or virtual machine runs it."],
            ["Quick to try, like a script", "A file can be a single print line, and kavach run starts it at once while you learn."],
            ["Statically typed", "Types are checked before anything runs, and worked out for you: you rarely write them."],
            ["No garbage collector", "Memory is freed the moment nothing uses it, so there are no pauses."],
            ["Safe for AI agents", "Every function says what it may touch: files, network, AI, payments. The compiler checks it, and an agent's limits and approvals are part of its code."],
            ["Built with Rust", "The compiler and runtime are written in Rust and compile through LLVM. Much of the standard library is written in Kavach itself."],
          ].map(([title, text]) => (
            <div key={title} className="rounded-xl border border-line bg-panel px-5 py-4">
              <p className="m-0 mb-1 text-base font-extrabold text-ink">{title}</p>
              <p className="m-0 text-[14.5px] leading-relaxed text-muted">{text}</p>
            </div>
          ))}
        </div>
        <p className="m-0 mb-4 max-w-[64ch] text-base text-muted">
          Kavach is a general-purpose language for real programs, open source under the MIT and Apache 2.0 licenses.
          Its keywords are English. Its name is the Hindi word for armor, <span lang="hi">{project.nameHindi}</span>,
          and people also search for it as KavachLang.
        </p>
        <p className="m-0 mb-6 max-w-[64ch] text-base text-muted">
          The course teaches one idea per page, from your first program to the GPU. Every example runs, and every
          claim links to its proof.
        </p>
        <div className="flex flex-wrap gap-3">
          <Link
            href="/docs/start/kavach-home/"
            className="inline-block rounded-[10px] bg-inv-bg px-6 py-[13px] text-[15.5px] font-bold text-inv-ink no-underline"
          >
            Start the course →
          </Link>
          <Link
            href="/docs/start/what-kavach-does-for-you/"
            className="inline-block rounded-[10px] border border-line px-6 py-[13px] text-[15.5px] font-bold text-ink no-underline"
          >
            What Kavach does for you
          </Link>
          <Link
            href="/docs/start/why-kavach/"
            className="inline-block rounded-[10px] border border-line px-6 py-[13px] text-[15.5px] font-bold text-ink no-underline"
          >
            Why another language?
          </Link>
        </div>
      </section>

      <HomePackages />

      <HomeSpeed />
      </main>
      <SiteFooter width="max-w-[1200px] min-[1600px]:max-w-[1480px]" />
    </div>
  );
}
