// One worker of check-playground-samples.mjs: runs samples in the
// playground engine through the page's own WASI shim (lib/wasi-run.ts),
// so what passes here is what a reader's browser does. A worker, so a
// sample that never ends can be stopped from outside, as the page does.

import { createRequire } from "node:module";
import path from "node:path";
import { parentPort, workerData } from "node:worker_threads";

const site = workerData.site;
const { createJiti } = createRequire(path.join(site, "package.json"))("jiti");
const { runWasi } = await createJiti(path.join(site, "/")).import("./lib/wasi-run.ts");
const { MAX_OUTPUT } = await createJiti(path.join(site, "/")).import("./lib/run-protocol.ts");

parentPort.on("message", async ({ id, file, code, stdin }) => {
  try {
    const r = await runWasi(workerData.engine, new TextEncoder().encode(stdin ?? ""), {
      args: ["engine", "run", file],
      files: { [file]: code },
      maxOutput: MAX_OUTPUT,
    });
    parentPort.postMessage({ id, ...r });
  } catch (e) {
    parentPort.postMessage({ id, crashed: e instanceof Error ? e.message : String(e) });
  }
});
parentPort.postMessage({ ready: true });
