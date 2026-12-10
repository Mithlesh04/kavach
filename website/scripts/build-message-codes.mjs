// The code of each message the site's samples show (spec 13.6), for the
// Reference's Compiler Messages pages (content/lessons/reference-messages.tsx),
// which group the messages by code. `kavach check --format json` gives each
// message with its code; the samples' .expect files give only the words.
//
// This writes data/message-codes.json: each sample's name, as pages use it
// (`habits/null.fails`), → the code of its first message: the first error
// of a .fails sample, the first warning of a .warns one, "panic" for a
// .panics one. A story across runs (a project with a `runs` file) gets the
// code of its first message only when `kavach check` gives the same words.
// The file is committed, so a machine without kavach still builds the pages.

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { findKavach } from "../lib/find-kavach.mjs";
import { kindOf, shownName } from "../lib/sample-kinds.mjs";

const root = process.cwd();
const samplesDir = path.join(root, "content", "samples");
const runsDir = path.join(root, "..", ".kavach", "sample-runs", `codes-${process.pid}`);
const out = path.join(root, "data", "message-codes.json");

const kavach = findKavach(root);
if (!kavach) {
  console.warn("build-message-codes: no kavach binary found (set KAVACH_BIN): data/message-codes.json kept as it is");
  process.exit(0);
}

/** Sample files and project folders, in a steady order (a project's own files are not samples). */
function* samples(dir) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const p = path.join(dir, e.name);
    if (e.isDirectory() && e.name.endsWith(".project")) yield p;
    else if (e.isDirectory()) yield* samples(p);
    else if (e.name.endsWith(".kav")) yield p;
  }
}

/** The first `error:` or `warning:` line of a sample's .expect, without its kind, or undefined. */
function firstMessage(sample) {
  const expect = sample.replace(/\.(kav|project)$/, ".expect");
  if (!fs.existsSync(expect)) return undefined;
  const line = fs.readFileSync(expect, "utf8").split(/\r?\n/).find((l) => /^(error|warning): /.test(l));
  return line?.replace(/^(error|warning): /, "");
}

/** Every message `kavach check --format json` gives for the sample, in a fresh folder of its own. */
function check(sample, n) {
  const dir = path.join(runsDir, String(n));
  const args = ["check", "--format", "json"];
  if (sample.endsWith(".project")) {
    fs.cpSync(sample, dir, { recursive: true });
  } else {
    fs.mkdirSync(dir, { recursive: true });
    const shown = shownName(path.basename(sample));
    fs.copyFileSync(sample, path.join(dir, shown));
    args.push(shown);
  }
  const r = spawnSync(kavach, args, { cwd: dir, encoding: "utf8", timeout: 60_000 });
  if (r.error) throw r.error;
  return r.stdout
    .split(/\r?\n/)
    .filter((l) => l.startsWith("{"))
    .map((l) => JSON.parse(l));
}

const codes = {};
let n = 0;
fs.rmSync(runsDir, { recursive: true, force: true });
try {
  for (const sample of samples(samplesDir)) {
    const name = path.relative(samplesDir, sample).split(path.sep).join("/").replace(/\.(kav|project)$/, "");
    const kind = kindOf(path.basename(sample));
    const story = fs.existsSync(path.join(sample, "runs"));
    if (kind === "panics") {
      codes[name] = "panic";
      continue;
    }
    const words = firstMessage(sample);
    if (kind !== "fails" && kind !== "warns" && !(story && words)) continue;
    const severity = kind === "warns" ? "warning" : "error";
    const said = check(sample, ++n);
    const first = story ? said[0] : said.find((m) => m.severity === severity);
    if (!first) {
      if (!story) console.warn(`build-message-codes: \`kavach check\` gives no ${severity} for ${name}`);
      continue;
    }
    const line = first.message.split("\n")[0]; // a `help:` may follow, on lines of its own
    if (story && line !== words) continue; // the story's message comes from another command
    if (words !== undefined && line !== words) {
      console.warn(`build-message-codes: ${name}: its .expect says "${words}", but \`kavach check\` says "${line}"`);
    }
    codes[name] = first.code;
  }
} finally {
  fs.rmSync(runsDir, { recursive: true, force: true });
}

// One line, as data/playground-samples.json: a generated file, not one to read or edit.
fs.writeFileSync(out, `${JSON.stringify(codes)}\n`);
console.log(`build-message-codes: ${Object.keys(codes).length} samples' message codes`);
