import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";

/**
 * Whether a sample runs in the playground (decision 0170), as
 * scripts/check-playground-samples.mjs found by running it there:
 * `runs`, with what it reads on standard input, or `why` it can't.
 * Keyed by the code the Edit button opens; code that is no whole sample
 * (a snippet) has no entry.
 */
export type Play = { sample: string; runs?: true; stdin?: string; why?: string };

let plays: Record<string, Play> | undefined;

export function playOf(code: string): Play | undefined {
  plays ??= JSON.parse(fs.readFileSync(path.join(process.cwd(), "data", "playground-samples.json"), "utf8")) as Record<string, Play>;
  return plays[createHash("sha1").update(code).digest("hex").slice(0, 16)];
}
