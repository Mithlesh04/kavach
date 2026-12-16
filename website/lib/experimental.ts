import { specTables } from "./spec-tables";

// Spec 12.8 lists the features that are still experimental: they may change
// in a minor version. The list is read from the spec's own table at build
// time, so a feature that leaves it loses its badge with the next build.

/**
 * One row of spec 12.8's table: the feature as the spec words it, the spec
 * sections it covers whole, and those only a part of which it covers.
 */
export type ExperimentalRow = { feature: string; sections: string[]; parts: string[] };

/** The sections a cell names as `part of [section 8.7](…)`: the rest of each is stable, so its pages get no badge. */
const partsIn = (cell: string): string[] => [...cell.matchAll(/\[section (\d+\.\d+)\]/g)].map((m) => m[1]);

/**
 * The section numbers a Spec cell cites: `[15](…)`, `[14.24](…)`, and a
 * range of one chapter's sections, `[8.3](…)–[8.6](…)`, as each section in it.
 */
export function citedIn(cell: string): string[] {
  const found: string[] = [];
  for (const m of cell.matchAll(/\[(\d+(?:\.\d+)?)\]\([^)]*\)(?:\s*–\s*\[(\d+)\.(\d+)\]\([^)]*\))?/g)) {
    const [, first, toChapter, toSection] = m;
    if (!toChapter) {
      found.push(first);
      continue;
    }
    const [chapter, from] = first.split(".");
    if (chapter !== toChapter || from === undefined) throw new Error(`spec 12.8: a range must stay in one chapter: ${m[0]}`);
    for (let s = Number(from); s <= Number(toSection); s++) found.push(`${chapter}.${s}`);
  }
  return found;
}

export const experimentalRows: ExperimentalRow[] = specTables("12-maintainability.md", "12.8")[0].rows.map(([feature, spec]) => ({
  feature,
  sections: citedIn(spec),
  parts: partsIn(spec),
}));

const cited = experimentalRows.flatMap((r) => r.sections);

/** Whether a spec section (`8.4`, `14.22`, `15.3`) falls under one of the sections listed. */
export const within = (spec: string, sections: string[]): boolean => sections.some((n) => spec === n || spec.startsWith(`${n}.`));

/** Whether the spec section a page teaches is experimental under spec 12.8. */
export const isExperimental = (spec: string): boolean => within(spec, cited);
