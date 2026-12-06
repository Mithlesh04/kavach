// The playground's runner (decision 0170): one Web Worker per run, so a
// program that never ends can be stopped from outside, with
// worker.terminate(), and only this worker is hurt by it. The page sends
// the engine and the program; the worker sends back the output as it is
// written, then how the run ended.

import { MAX_OUTPUT, type RunEvent, type RunRequest } from "./run-protocol";
import { runWasi } from "./wasi-run";

const post = (e: RunEvent) => (self as unknown as Worker).postMessage(e);

self.onmessage = async (msg: MessageEvent<RunRequest>) => {
  const { engine, file, source, stdin } = msg.data;
  // One decoder for each stream, so a character split across two writes comes out whole.
  const decoders = { 1: new TextDecoder(), 2: new TextDecoder() };
  try {
    const result = await runWasi(engine, new TextEncoder().encode(stdin), {
      args: ["engine", "run", file],
      files: { [file]: source },
      maxOutput: MAX_OUTPUT,
      onWrite: (fd, bytes) => post({ kind: "out", fd, text: decoders[fd].decode(bytes, { stream: true }) }),
    });
    post({ kind: "done", exit: result.exit, cut: result.cut, trap: result.trap });
  } catch (e) {
    // The engine could not start at all.
    post({ kind: "crashed", why: e instanceof Error ? e.message : String(e) });
  }
};
