import { specTables } from "./spec-tables";

// Spec 12.8 lists the features that are still experimental: they may change
// in a minor version. The list is read from the spec's own table at build
// time, so a feature that leaves it loses its badge with the next build.

/**
 * The table cites chapter 8 whole, but its row names only agents: `agent`,
 * approvals, `ask<T>`, models and providers. Capabilities (8.1, 8.2) and
 * secrets (8.7) are in chapter 8 too, and they stay stable.
 */
const NARROWER: Record<string, string[]> = { "8": ["8.3", "8.4", "8.5", "8.6", "8.8", "8.9"] };

/** One row of spec 12.8's table: the feature as the spec words it, and the spec sections it covers. */
export type ExperimentalRow = { feature: string; sections: string[] };

export const experimentalRows: ExperimentalRow[] = specTables("12-maintainability.md", "12.8")[0].rows.map(([feature, spec]) => ({
  feature,
  sections: [...spec.matchAll(/\[(\d+(?:\.\d+)?)\]/g)].flatMap((m) => NARROWER[m[1]] ?? [m[1]]),
}));

const cited = new Set(experimentalRows.flatMap((r) => r.sections));
for (const [n, parts] of Object.entries(NARROWER)) {
  if (!cited.has(parts[0])) throw new Error(`lib/experimental.ts: spec 12.8 no longer cites ${n}; update NARROWER`);
}

/** Whether a spec section (`8.4`, `14.22`, `15.3`) falls under one of the sections listed. */
export const within = (spec: string, sections: string[]): boolean => sections.some((n) => spec === n || spec.startsWith(`${n}.`));

/** Whether the spec section a page teaches is experimental under spec 12.8. */
export const isExperimental = (spec: string): boolean => within(spec, [...cited]);
