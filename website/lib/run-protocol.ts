// What the playground page and its runner worker (run-worker.ts) say to
// each other (decision 0170). Apart from the worker, so importing these
// never loads the worker's code into the page.

export type RunRequest = { engine: WebAssembly.Module; file: string; source: string; stdin: string };

export type RunEvent =
  | { kind: "out"; fd: 1 | 2; text: string }
  | { kind: "done"; exit: number; cut: boolean; trap?: string }
  | { kind: "crashed"; why: string };

/** Output stops here (decision 0170). */
export const MAX_OUTPUT = 1024 * 1024;
