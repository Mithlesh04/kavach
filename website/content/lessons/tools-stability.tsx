import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { course } from "@/lib/course";
import { experimentalRows, within } from "@/lib/experimental";
import { hasContent } from "@/lib/site";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P } from "./parts";
import { stdModules } from "./reference-std";
import { Cell, Table } from "./spec-table";

// ---------- Stable and Experimental ----------
//
// Spec 12.8: every feature is stable unless its table lists it as
// experimental. The table is read from the spec (lib/experimental.ts), and
// each row links the pages of this site that teach it.

const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** Spec 12.8's table, each row with the pages of this site that teach it. Built at render: `hasContent` reads every lesson, this one included. */
function ExperimentalTable() {
  // Every course page with content, and the spec section it teaches: a module page's comes from its module.
  const pages = course
    .flatMap((part) => part.pages.map((page) => ({ key: `${part.slug}/${page.slug}`, title: page.title, part: part.title, spec: page.spec })))
    .filter((p) => hasContent(p.key))
    .map((p) => ({ ...p, spec: stdModules.find((m) => m.key === p.key)?.number ?? p.spec }));
  // Two pages with one title ("Agents") say which part each is in.
  const label = (p: (typeof pages)[number]) => (pages.filter((q) => q.title === p.title).length > 1 ? `${p.title} (${p.part})` : p.title);
  const links = (sections: string[]) =>
    pages
      .filter((p) => within(p.spec, sections))
      .map((p, i) => (
        <span key={p.key}>
          {i > 0 && ", "}
          <Link href={`/docs/${p.key}/`}>{label(p)}</Link>
        </span>
      ));
  return (
    <div className="overflow-x-auto">
      <table className="w-full border-collapse text-[15px]">
        <thead>
          <tr className="border-b border-line text-left text-soft">
            <th className="py-2 pr-4 font-bold">Experimental feature</th>
            <th className="py-2 font-bold">Pages</th>
          </tr>
        </thead>
        <tbody>
          {experimentalRows.map((row) => (
            <tr key={row.feature} className="border-b border-line align-top">
              <td className="py-2 pr-4"><Cell text={row.feature} /></td>
              <td className="py-2">
                {links(row.sections)}
                {row.parts.length > 0 && <>{links(row.sections).length > 0 && "; "}part of {links(row.parts).length > 0 ? links(row.parts) : `spec ${row.parts.join(", ")}`}</>}
                {row.parts.length === 0 && links(row.sections).length === 0 && `spec ${row.sections.join(", ")}`}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export const stabilityDoc: LessonDoc = {
  lead: "Every feature of Kavach is stable unless spec 12.8 lists it as experimental. A change that breaks a stable feature comes only in a new edition, which each package chooses; an experimental one may change in any minor version.",
  simple: <>Think of a building where many floors are finished and others are still behind scaffolding. You can move into a finished floor and trust it to stay as it is. A floor behind scaffolding works, but its walls may still move.</>,
  minutes: 3,
  before: ["tools/packages"],
  body: (
    <>
      <P>
        One list, in one place, says what may still change. Anything not on it is stable. The list is long on purpose, as
        many parts are new and few people have used them. These are experimental today, with the pages that teach them:
      </P>
      <ExperimentalTable />
      <ul className={list}>
        <li>Each of those pages has an <strong>◆ Experimental</strong> mark under its title, linking here.</li>
        <li>Where a row says <em>part of</em> a page, the rest of that page is stable, and the page has no mark.</li>
        <li>When a feature settles, it leaves the list, and the release notes say so.</li>
      </ul>
      <H2>What 1.0 promises</H2>
      <P>
        From version 1.0 on, code that compiles today keeps compiling, and does the same, as long as it uses only stable
        features. A change that would break it comes only in a new{" "}
        <Link href="/docs/tools/editions/">edition</Link>, which each package chooses. An experimental feature may change in
        any minor version, such as 1.1.
      </P>
      <P>
        Two changes may come in any version, and the release notes list them: the fix of a result that was wrong, and an
        error for a program that always fails.
      </P>
      <H2>What a minor version may add</H2>
      <P>A new minor version can add things. A program can notice some of them:</P>
      <Table {...specTables("10-modules-and-packages/08-editions.md", "10.8")[0]} />
      <P>So end a <C>match</C> on a standard library&apos;s error with <C>_</C>. It also takes the variants a later version adds:</P>
      <Ex name="match/later-variants" />
      <H2>Which systems</H2>
      <P>
        Version 1.0 is for Windows and Linux on 64-bit Intel and AMD processors. macOS, ARM processors, the package
        registry and the speed targets are planned for 2.0.
      </P>
      <H2>What 1.0 isn&apos;t</H2>
      <ul className={list}>
        <li>No outside firm has checked its security. Don&apos;t make Kavach the only guard of something valuable.</li>
        <li>We know of no one who uses it in production yet.</li>
        <li>Some commands the spec describes aren&apos;t built. The spec marks such parts as not built yet.</li>
      </ul>
      <SrcRef file="docs/vision/version-1.md" label="what Kavach 1.0 is, and what it isn't" />
      <SrcRef file="docs/vision/roadmap.md" label="the roadmap · what 1.0 covers" />
      <Note>
        Using an experimental feature gives no warning and needs no setting in <code>kavach.toml</code>: this list and
        the mark on its pages are what tell you.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/12-maintainability.md" label="spec 12.8 · stable and experimental features" />
        <SrcRef file="docs/decisions/0190-stable-and-experimental-features.md" label="decision 0190" />
      </div>
    </>
  ),
};
