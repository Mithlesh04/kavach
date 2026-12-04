"use client";

// Running a playground program (decision 0170): a fresh worker per run,
// output streamed in as it is written, and the run ended from outside
// after 10 seconds or when the reader presses Stop.

import { useCallback, useEffect, useRef, useState } from "react";
import type { RunEvent, RunRequest } from "@/lib/run-protocol";

/** A run's time limit (decision 0170): what the reader would wait for. */
export const RUN_LIMIT_MS = 10_000;

export type Piece = { fd: 1 | 2; text: string };

export type Ended =
  | { how: "exited"; exit: number }
  | { how: "cut" }
  | { how: "timeout" }
  | { how: "stopped" }
  | { how: "crashed"; why: string };

export type Run =
  | { kind: "idle" }
  | { kind: "running"; source: string; out: Piece[] }
  | { kind: "ended"; source: string; out: Piece[]; ended: Ended };

export function useRunner() {
  const [run, setRun] = useState<Run>({ kind: "idle" });
  const worker = useRef<Worker | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const pending = useRef<Piece[]>([]);
  const frame = useRef<number | null>(null);

  // Output arrives in many small pieces; the page redraws once a frame.
  const flush = useCallback(() => {
    frame.current = null;
    const more = pending.current;
    pending.current = [];
    if (more.length === 0) return;
    setRun((r) => (r.kind === "idle" ? r : { ...r, out: joined(r.out, more) }));
  }, []);

  const end = useCallback(
    (ended: Ended) => {
      worker.current?.terminate();
      worker.current = null;
      if (timer.current) clearTimeout(timer.current);
      timer.current = null;
      if (frame.current !== null) cancelAnimationFrame(frame.current);
      flush();
      setRun((r) => (r.kind === "running" ? { kind: "ended", source: r.source, out: r.out, ended } : r));
    },
    [flush],
  );

  const start = useCallback(
    (req: RunRequest) => {
      end({ how: "stopped" });
      const w = new Worker(new URL("../lib/run-worker.ts", import.meta.url), { type: "module" });
      worker.current = w;
      pending.current = [];
      setRun({ kind: "running", source: req.source, out: [] });
      w.onmessage = (msg: MessageEvent<RunEvent>) => {
        if (worker.current !== w) return;
        const e = msg.data;
        if (e.kind === "out") {
          pending.current.push({ fd: e.fd, text: e.text });
          frame.current ??= requestAnimationFrame(flush);
        } else if (e.kind === "done") end(e.trap ? { how: "crashed", why: e.trap } : e.cut ? { how: "cut" } : { how: "exited", exit: e.exit });
        else end({ how: "crashed", why: e.why });
      };
      w.onerror = (e) => {
        if (worker.current === w) end({ how: "crashed", why: e.message || "the runner failed to start" });
      };
      timer.current = setTimeout(() => end({ how: "timeout" }), RUN_LIMIT_MS);
      w.postMessage(req);
    },
    [end, flush],
  );

  const stop = useCallback(() => end({ how: "stopped" }), [end]);

  // Leaving the page ends a run still going.
  useEffect(() => () => worker.current?.terminate(), []);

  return { run, start, stop };
}

/** `out` with `more` added, pieces of one stream in a row merged into one. */
function joined(out: Piece[], more: Piece[]): Piece[] {
  const all = out.slice();
  for (const p of more) {
    const last = all[all.length - 1];
    if (last && last.fd === p.fd) all[all.length - 1] = { fd: p.fd, text: last.text + p.text };
    else all.push(p);
  }
  return all;
}
