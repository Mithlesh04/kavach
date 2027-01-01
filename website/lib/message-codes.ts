import fs from "node:fs";
import path from "node:path";
import codesBySample from "@/data/message-codes.json";
import { allNodes } from "./nav";
import { kindOf } from "./sample-kinds.mjs";
import { samplePages, sampleNames } from "./sample-pages";
import { hasContent } from "./site";
import { fileTables } from "./spec-tables";

// The messages the site's samples show, each with its code (spec 13.6),
// for the Reference's Compiler Messages pages. The words come from the
// samples' .expect files, which scripts/check-samples.mjs holds to what the
// real kavach prints; the codes come from data/message-codes.json, which
// scripts/build-message-codes.mjs writes from `kavach check --format json`.

export type Message = {
  kind: "error" | "warning" | "panic";
  text: string;
  /** Its code; undefined for a message `kavach check` doesn't give (a command's own, or one from a run). */
  code?: string;
  /** The sample shown for it: one written for this reference (`messages/…`) when there is one. */
  sample: string;
  /** When it happens, and how to fix it: the first comment lines of a `messages/` sample. */
  when?: string;
  fix?: string;
  /** The first page, in course order, that shows it; undefined when only this reference does. */
  key?: string;
};

const samplesDir = path.join(process.cwd(), "content", "samples");
const coded: Record<string, string> = codesBySample;

/** Whether a sample is a project folder. */
export const isProject = (name: string) => fs.existsSync(path.join(samplesDir, `${name}.project`));

/** Whether a project sample is a story across runs: a `runs` file, one command per line. */
const isStory = (name: string) => fs.existsSync(path.join(samplesDir, `${name}.project`, "runs"));

/** The message lines of one sample's checked output. */
function linesOf(name: string): string[] {
  const kind = kindOf(isProject(name) ? `${name}.project` : `${name}.kav`);
  const expect = path.join(samplesDir, `${name}.expect`);
  if (!fs.existsSync(expect)) return [];
  const lines = fs.readFileSync(expect, "utf8").replace(/\r\n/g, "\n").split("\n");
  if (kind === "fails" && !isStory(name)) return lines.slice(0, 1);
  if (kind === "fails" || kind === "warns" || kind === "panics" || isStory(name)) {
    return lines.filter((l) => /^(error|warning|panic): /.test(l));
  }
  return [];
}

/** A `messages/` sample's first comment lines: when the message happens, and `Fix: …`. */
function notesOf(name: string): { when?: string; fix?: string } {
  if (!name.startsWith("messages/")) return {};
  const file = isProject(name) ? path.join(`${name}.project`, "src", "main.kav") : `${name}.kav`;
  const [first = "", second = ""] = fs.readFileSync(path.join(samplesDir, file), "utf8").split(/\r?\n/);
  const when = first.match(/^\/\/ (.*)$/)?.[1].trim();
  const fix = second.match(/^\/\/ Fix: (.*)$/)?.[1].trim();
  return { when, fix };
}

/**
 * Every message the site's samples show, once each: from a sample a page
 * shows, or one written for this reference. Rendered, not built when the
 * module loads: it needs every lesson, and the Reference is among them.
 */
export function messages(): Message[] {
  const order = new Map(allNodes().map((n, i) => [n.key, i]));
  const pages = samplePages();
  const firstPage = (name: string) =>
    (pages.get(name) ?? [])
      .filter((k) => hasContent(k) && order.has(k))
      .sort((a, b) => order.get(a)! - order.get(b)!)[0];
  const found = new Map<string, Message>();
  for (const name of sampleNames()) {
    const key = firstPage(name);
    const own = name.startsWith("messages/");
    if (!key && !own) continue; // a sample no page shows has no place to explain it
    linesOf(name).forEach((line, i) => {
      const [, kind, text] = line.match(/^(error|warning|panic): (.*)$/) ?? [];
      if (!kind) return;
      // A story's code is its first message's; a .warns sample's warnings share theirs.
      const code = kind === "panic" ? "panic" : isStory(name) && i > 0 ? undefined : coded[name];
      const seen = found.get(line);
      if (!seen) {
        found.set(line, { kind: kind as Message["kind"], text, code, sample: name, key, ...notesOf(name) });
        return;
      }
      seen.code ??= code;
      if (own && !seen.sample.startsWith("messages/")) Object.assign(seen, { sample: name, ...notesOf(name) });
      if (key && (!seen.key || order.get(key)! < order.get(seen.key)!)) seen.key = key;
    });
  }
  const rank = (m: Message) => (m.key ? order.get(m.key)! : order.size);
  return [...found.values()].sort((a, b) => rank(a) - rank(b) || a.text.localeCompare(b.text));
}

/** One of spec 13.6's tables, by its first header: `Code`, `Mistake` or `Habit`. */
export function codeTable(first: string) {
  const t = fileTables("docs/spec/13-ai-tooling/06-errors-with-fixes.md").find((x) => x.header[0] === first);
  if (!t) throw new Error(`docs/spec/13-ai-tooling/06-errors-with-fixes.md: no ${first} table`);
  return t;
}

/**
 * A row's meaning for each of its codes: split at the commas outside
 * parentheses and backticks when they give one part per code (`unused`,
 * `style`, `too-long`), else the whole meaning for each.
 */
function meaningsOf(codes: string[], text: string): string[] {
  const [, lead = "", rest] = text.match(/^(\w+: )?(.*)$/)!;
  const parts: string[] = [];
  let [depth, tick, start] = [0, false, 0];
  for (let i = 0; i < rest.length; i++) {
    if (rest[i] === "`") tick = !tick;
    else if (!tick && rest[i] === "(") depth++;
    else if (!tick && rest[i] === ")") depth--;
    else if (!tick && depth === 0 && rest.startsWith(", ", i)) {
      parts.push(rest.slice(start, i));
      start = i + 2;
    }
  }
  parts.push(rest.slice(start));
  if (codes.length === 1 || parts.length !== codes.length) return codes.map(() => text);
  return parts.map((p) => {
    const s = `${lead}${p.replace(/^(or|and) /, "")}`;
    return s[0].toUpperCase() + s.slice(1);
  });
}

/** Every code, in the spec's order, with what its messages say; then `panic`, for a program that stopped. */
export function codeList(): { code: string; meaning: string }[] {
  const list = codeTable("Code").rows.flatMap(([cell, text]) => {
    const codes = [...cell.matchAll(/`([\w-]+)`/g)].map((m) => m[1]);
    const meanings = meaningsOf(codes, text);
    return codes.map((code, i) => ({ code, meaning: meanings[i] }));
  });
  return [...list, { code: "panic", meaning: "A running program stopped: a bug, not an expected failure (5.6)" }];
}

/** The rows of "Which code a mistake gets" that give this code: mistake and example. */
export function mistakesFor(code: string): string[][] {
  return codeTable("Mistake")
    .rows.filter((r) => r[1].includes(`\`${code}\``)) // a row may give two codes
    .map(([mistake, , example]) => [mistake, example]);
}
