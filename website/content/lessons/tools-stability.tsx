import Link from "next/link";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { course } from "@/lib/course";
import { experimentalRows, within } from "@/lib/experimental";
import { hasContent } from "@/lib/site";
import { H2, Note, P } from "./parts";
import { stdModules } from "./reference-std";
import { Cell } from "./spec-table";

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
                {pages
                  .filter((p) => within(p.spec, row.sections))
                  .map((p, i) => (
                    <span key={p.key}>
                      {i > 0 && ", "}
                      <Link href={`/docs/${p.key}/`}>{label(p)}</Link>
                    </span>
                  ))}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export const stabilityDoc: LessonDoc = {
  lead: "Every feature of Kavach is stable unless spec 12.8 lists it as experimental. After 1.0, a stable feature changes only in a new major version; an experimental one may still change in a minor version.",
  simple: <>Think of a building where most floors are finished and a few are still behind scaffolding. You can move into a finished floor and trust it to stay as it is. A floor behind scaffolding works, but its walls may still move.</>,
  minutes: 3,
  before: ["tools/packages"],
  body: (
    <>
      <P>
        One list, in one place, says what may still change. Anything not on it is stable. These are experimental today,
        with the pages that teach them:
      </P>
      <ExperimentalTable />
      <ul className={list}>
        <li>Each of those pages has an <strong>◆ Experimental</strong> mark under its title, linking here.</li>
        <li>In chapter 8 only the agents are experimental. Capabilities and secrets are stable.</li>
        <li>When a feature settles, it leaves the list, and the release notes say so.</li>
      </ul>
      <H2>Before 1.0</H2>
      <P>
        Kavach is not at 1.0 yet, so today any feature may still change. The list says which ones are most likely to:
        the promise that a stable feature changes only in a major version starts at 1.0.
      </P>
      <Note>
        Whether using an experimental feature should warn, or need a setting in <code>kavach.toml</code>, is not decided
        yet. It is an open question in spec 12.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/12-maintainability.md" label="spec 12.8 · stable and experimental features" />
        <SrcRef file="docs/decisions/0190-stable-and-experimental-features.md" label="decision 0190" />
      </div>
    </>
  ),
};
