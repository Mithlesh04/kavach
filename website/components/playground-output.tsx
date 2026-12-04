"use client";

// What a playground run printed (decision 0170), in the terminal: the
// program's output as it comes, its errors in red, then how it ended.

import { RUN_LIMIT_MS, type Ended, type Run } from "./playground-runner";
import { MAX_OUTPUT } from "@/lib/run-protocol";

/** The closing line: how the run ended, said as `kavach run` would, or why it was stopped. */
function endLine(ended: Ended): { text: string; tone: string } | null {
  switch (ended.how) {
    case "exited":
      return ended.exit === 0 ? null : { text: `exited with code ${ended.exit}`, tone: "text-[var(--term-red)]" };
    case "cut":
      return { text: `stopped: the output passed ${MAX_OUTPUT / 1024 / 1024} MB`, tone: "text-[var(--term-yellow)]" };
    case "timeout":
      return {
        text: `stopped after ${RUN_LIMIT_MS / 1000} seconds: the playground's limit. Run it with \`kavach run\` to go on`,
        tone: "text-[var(--term-yellow)]",
      };
    case "stopped":
      return { text: "stopped", tone: "text-[var(--term-yellow)]" };
    case "crashed":
      return { text: `the engine stopped: ${ended.why}`, tone: "text-[var(--term-red)]" };
  }
}

export function RunOutput({ run }: { run: Exclude<Run, { kind: "idle" }> }) {
  const end = run.kind === "ended" ? endLine(run.ended) : null;
  return (
    <>
      {run.out.length > 0 && (
        <pre tabIndex={0} className="m-0 max-h-[24rem] overflow-auto whitespace-pre text-[var(--term-out)]">
          {run.out.map((p, i) => (
            <span key={i} className={p.fd === 2 ? "text-[var(--term-red)]" : undefined}>
              {p.text}
            </span>
          ))}
        </pre>
      )}
      {run.kind === "running" && <p className="m-0 text-code-soft">running…</p>}
      {run.kind === "ended" && run.out.length === 0 && !end && (
        <p className="m-0 text-code-soft">(the program printed nothing)</p>
      )}
      {end && <p className={`m-0 ${end.tone}`}>{end.text}</p>}
    </>
  );
}
