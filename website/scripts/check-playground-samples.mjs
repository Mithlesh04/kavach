// Which samples run in the playground (decision 0170, item 8): every
// one-file sample runs in the playground engine, through the page's own
// WASI shim, and its output is compared with its .expect, as
// check-samples.mjs compares `kavach run`'s. A sample that matches gets
// "Edit and run"; one that doesn't opens in the playground for checking,
// and the page says why. The answer is written to
// data/playground-samples.json, keyed by the code the Edit button opens.
//
// It needs the engine (public/playground/engine.wasm, from
// build-playground.mjs); without it the file is left as it is.

import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { Worker } from "node:worker_threads";
import { inputOf, kindOf, shownName } from "../lib/sample-kinds.mjs";

const root = process.cwd();
const samplesDir = path.join(root, "content", "samples");
const enginePath = path.join(root, "public", "playground", "engine.wasm");
const outPath = path.join(root, "data", "playground-samples.json");
const LIMIT_MS = 10_000; // The page's limit (components/playground-runner.ts).
// A folder name (`for`) checks only its samples, and prints without writing the file.
const only = process.argv[2];

if (!fs.existsSync(enginePath)) {
  console.warn("check-playground-samples: no engine built — data/playground-samples.json left as it is");
  process.exit(0);
}

/** The code the page shows, and its Edit button opens (lib/samples.ts, loadSample). */
const shownCode = (text) =>
  text
    .replace(/\r\n/g, "\n")
    .replace(/\n+fn main\(\) \{\n?\}\s*$/, "")
    .trimEnd();
const keyOf = (code) => createHash("sha1").update(code).digest("hex").slice(0, 16);

/** Why a kind of sample never runs in the playground. */
const never = {
  test: "it is a test: run it with `kavach test`",
  lib: "it builds a C library: run it with `kavach build --lib`",
  native: "it needs native code: run it with `kavach run --native`",
  shown: "it opens a window: run it with `kavach run`",
};

function* sampleFiles(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, entry.name);
    if (entry.isDirectory() && !entry.name.endsWith(".project")) yield* sampleFiles(p);
    else if (entry.isFile() && entry.name.endsWith(".kav")) yield p;
  }
}

/** What a run gives for a sample of this kind, made as check-samples.mjs makes it, or why it can't. */
function result(kind, r) {
  const crash = r.crashed ?? r.trap;
  if (crash) return { why: crash.startsWith("stack overflow") ? "it recurses deeper than a browser allows" : `the engine stopped: ${crash}` };
  if (r.timeout) return { why: "it runs longer than the playground's 10 seconds" };
  if (r.cut) return { why: "it prints more than the playground's 1 MB" };
  const err = r.stderr.split(/\r?\n/);
  const panic = err.find((l) => l.startsWith("panic:"));
  const out = r.stdout.trimEnd();
  switch (kind) {
    case "fails":
      return { got: err.find((l) => l.startsWith("error")) ?? err[0] };
    case "panics":
      return { got: `${out}\n${panic ?? "(no panic line)"}` };
    case "warns":
      return { got: [err.filter((l) => l.startsWith("warning:")).join("\n"), out, panic].filter(Boolean).join("\n") };
    case "dry":
      return { got: [out, ...err.filter((l) => l.startsWith("[dry run]"))].filter(Boolean).join("\n") };
    default:
      return r.exit === 0 ? { got: out } : { got: `${out}\n${err.find(Boolean) ?? ""}` };
  }
}

const engine = await WebAssembly.compile(fs.readFileSync(enginePath));
const jobs = [];
const answers = {};
for (const file of sampleFiles(samplesDir)) {
  const name = path.relative(samplesDir, file).replace(/\\/g, "/").replace(/\.kav$/, "");
  if (only && !name.startsWith(`${only}/`)) continue;
  const code = shownCode(fs.readFileSync(file, "utf8"));
  const kind = kindOf(path.basename(file));
  const stdin = inputOf(file, fs.existsSync, (p) => fs.readFileSync(p, "utf8"));
  const key = keyOf(code);
  if (never[kind]) answers[key] = { sample: name, why: never[kind] };
  else jobs.push({ name, key, kind, code, stdin, file: shownName(path.basename(file)), expect: file.replace(/\.kav$/, ".expect") });
}

/** A pool of workers; one that runs past the limit is stopped and replaced. */
async function runAll(list, size) {
  let next = 0;
  const one = () =>
    new Promise((resolve) => {
      const w = new Worker(new URL("./playground-sample-worker.mjs", import.meta.url), {
        workerData: { site: root, engine },
        resourceLimits: { stackSizeMb: 1 },
      });
      let job = null;
      let timer = null;
      const take = () => {
        if (next >= list.length) return void w.terminate().then(resolve);
        job = list[next++];
        timer = setTimeout(() => {
          job.run = { timeout: true };
          w.terminate().then(() => one().then(resolve));
        }, LIMIT_MS);
        w.postMessage({ id: next, file: job.file, code: job.code, stdin: job.stdin });
      };
      w.on("message", (m) => {
        if (m.ready) return take();
        clearTimeout(timer);
        job.run = m;
        take();
      });
      w.on("error", (e) => {
        clearTimeout(timer);
        if (job) job.run = { crashed: e.message };
        one().then(resolve);
      });
    });
  await Promise.all(Array.from({ length: size }, one));
}

await runAll(jobs, Math.max(1, Math.min(4, os.availableParallelism() - 1)));
let runs = 0;
for (const job of jobs) {
  const r = result(job.kind, job.run ?? { crashed: "no answer" });
  const want = fs.existsSync(job.expect) ? fs.readFileSync(job.expect, "utf8").replace(/\r\n/g, "\n").trim() : null;
  if (r.got !== undefined && r.got.replace(/\r\n/g, "\n").trim() === want) {
    answers[job.key] = { sample: job.name, runs: true, ...(job.stdin ? { stdin: job.stdin } : {}) };
    runs++;
  } else {
    // A refusal the program stopped at, or handled and printed (`Unavailable(reason: "the playground has no GPU: …")`).
    const refused = `${job.run?.stderr ?? ""}\n${job.run?.stdout ?? ""}`.match(/the playground (?:can't|has no)[^"\n]*/)?.[0];
    const why = r.why ?? refused ?? "it prints something different in the browser";
    if (!r.why && !refused) console.log(`DIFFERS  ${job.name}\n  expected: ${JSON.stringify(want)}\n  got:      ${JSON.stringify(r.got)}`);
    answers[job.key] = { sample: job.name, why };
  }
}
const sorted = Object.fromEntries(Object.entries(answers).sort(([, a], [, b]) => a.sample.localeCompare(b.sample)));
// One line, as the other generated data files: the 500-line rule counts what we write by hand.
if (!only) fs.writeFileSync(outPath, `${JSON.stringify(sorted)}\n`);
console.log(`check-playground-samples: ${runs} of ${Object.keys(answers).length} samples run in the playground`);
