"use client";

// The playground (decision 0078): a program typed here is checked by the
// real compiler, built for WebAssembly and running in this browser —
// nothing is sent anywhere. It looks like the site's other code windows:
// the same grammar colors the code (through Shiki's JavaScript engine,
// since there is no build step for what a visitor types), and the same
// terminal shows what `kavach check` says.

import { useCallback, useEffect, useRef, useState } from "react";
import { createHighlighterCore, type HighlighterCore } from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";
import { kavachTheme } from "@/lib/code-theme";
import { runWasi } from "@/lib/wasi-run";
import { useRunner } from "./playground-runner";
import { RunOutput } from "./playground-output";

/** The program's file name, in the tab, in messages and in the run. */
const FILE = "playground.kav";

export type Starter = { name: string; code: string };

type Message = {
  severity: "error" | "warning";
  start: number;
  end: number;
  text: string;
  rendered: string;
};

type State =
  | { kind: "loading" }
  | { kind: "missing" }
  | { kind: "checked"; messages: Message[] }
  | { kind: "broken"; why: string };

const base = () => process.env.NEXT_PUBLIC_BASE_PATH ?? "";

function canUnbrotli(): boolean {
  try {
    new DecompressionStream("brotli" as CompressionFormat);
    return true;
  } catch {
    return false;
  }
}

let enginePromise: Promise<WebAssembly.Module> | null = null;
function engine(): Promise<WebAssembly.Module> {
  enginePromise ??= (async () => {
    // The brotli copy is a third of what the host sends for engine.wasm;
    // a browser that can't unpack brotli itself takes engine.wasm.
    if (canUnbrotli()) {
      const res = await fetch(`${base()}/playground/engine.wasm.br`);
      if (res.ok && res.body) {
        return WebAssembly.compile(await new Response(res.body.pipeThrough(new DecompressionStream("brotli" as CompressionFormat))).arrayBuffer());
      }
    }
    const res = await fetch(`${base()}/playground/engine.wasm`);
    if (!res.ok) throw new Error(`status ${res.status}`);
    return WebAssembly.compile(await res.arrayBuffer());
  })();
  return enginePromise;
}

let coloristPromise: Promise<HighlighterCore> | null = null;
function colorist(): Promise<HighlighterCore> {
  coloristPromise ??= (async () => {
    const load = async (file: string) => {
      const res = await fetch(`${base()}/playground/${file}`);
      if (!res.ok) throw new Error(`status ${res.status}`);
      return res.json();
    };
    // The embedded grammar colors SQL in `sql"…"`, injected into Kavach code as in VS Code;
    // Kavach's grammar includes the contextual one, words that are keywords only in one place.
    const [grammar, contextual, embedded, sql] = await Promise.all([load("kavach.tmLanguage.json"), load("kavach-contextual.tmLanguage.json"), load("kavach-embedded.tmLanguage.json"), import("shiki/langs/sql.mjs")]);
    return createHighlighterCore({
      themes: [kavachTheme],
      langs: [{ ...contextual, name: "kavach-contextual" }, { ...grammar, name: "kavach" }, ...sql.default, { ...embedded, name: "kavach-embedded", injectTo: ["source.kavach"] }],
      engine: createJavaScriptRegexEngine({ forgiving: true }),
    });
  })();
  return coloristPromise;
}

/// 1-based line of a byte offset in `src`.
function lineOf(src: string, offset: number): number {
  const before = new TextDecoder().decode(new TextEncoder().encode(src).subarray(0, offset));
  return (before.match(/\n/g)?.length ?? 0) + 1;
}

/** A terminal line's color, as the site's code windows color it. */
function lineColor(line: string): string {
  if (line.startsWith("error")) return "text-[var(--term-red)]";
  if (line.startsWith("warning")) return "text-[var(--term-yellow)]";
  return "";
}

const mono = "font-mono text-[13.5px] leading-[1.8] max-sm:text-[12.5px]";

export function PlaygroundEditor({ starters }: { starters: Starter[] }) {
  const [source, setSource] = useState(starters[0]?.code ?? "");
  const [colored, setColored] = useState<string | null>(null);
  const [state, setState] = useState<State>({ kind: "loading" });
  const run = useRef(0);
  const shineRun = useRef(0);
  const preRef = useRef<HTMLDivElement>(null);
  const [stdin, setStdin] = useState("");
  // Why the sample opened here can't run in the playground, when it can't.
  const [why, setWhy] = useState<string | null>(null);
  const { run: program, start, stop } = useRunner();
  // The terminal shows the run only while the code is what ran; an edit goes back to checking.
  const shown = program.kind !== "idle" && program.source === source ? program : null;
  const running = program.kind === "running";
  const onRun = async () => {
    try {
      start({ engine: await engine(), file: FILE, source, stdin });
    } catch {
      // The check's own line already says the engine is missing or broken.
    }
  };

  // A sample's Edit button opens the playground with its code in the
  // address: #code= and the code's UTF-8 bytes in base64url, then its
  // standard input (stdin=, the same way) and why it can't run here (why=).
  useEffect(() => {
    const said = new URLSearchParams(window.location.hash.slice(1));
    const unpack = (packed: string) =>
      new TextDecoder().decode(Uint8Array.from(atob(packed.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0)));
    try {
      const code = said.get("code");
      // eslint-disable-next-line react-hooks/set-state-in-effect -- the address is only readable once mounted
      if (code) setSource(unpack(code));
      const input = said.get("stdin");
      if (input) setStdin(unpack(input));
      setWhy(said.get("why"));
    } catch {
      // A damaged address keeps the first starter.
    }
  }, []);

  const check = useCallback(async (src: string) => {
    const mine = ++run.current;
    try {
      const mod = await engine();
      const result = await runWasi(mod, new TextEncoder().encode(src));
      if (run.current !== mine) return; // A newer check took over.
      const answer = JSON.parse(result.stdout) as { messages?: Message[]; failed?: string };
      if (answer.messages) setState({ kind: "checked", messages: answer.messages });
      else setState({ kind: "broken", why: answer.failed ?? "no answer" });
    } catch (e) {
      if (run.current !== mine) return;
      const why = e instanceof Error ? e.message : String(e);
      setState(why.startsWith("status 4") ? { kind: "missing" } : { kind: "broken", why });
    }
  }, []);

  useEffect(() => {
    const soon = setTimeout(() => void check(source), 350);
    return () => clearTimeout(soon);
  }, [source, check]);

  // Colors follow every keystroke; until the grammar is here, the code
  // shows plain in the same metrics, so nothing jumps.
  useEffect(() => {
    const mine = ++shineRun.current;
    void colorist()
      .then((hl) => {
        if (shineRun.current !== mine) return;
        setColored(hl.codeToHtml(source, { lang: "kavach", theme: "kavach-dark" }));
      })
      .catch(() => {});
  }, [source]);

  // Tab indents instead of leaving the editor.
  const onKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key !== "Tab") return;
    e.preventDefault();
    const area = e.currentTarget;
    const { selectionStart: at, selectionEnd: to, value } = area;
    setSource(value.slice(0, at) + "    " + value.slice(to));
    requestAnimationFrame(() => area.setSelectionRange(at + 4, at + 4));
  };

  const lines = source.split("\n").length;
  const messages = state.kind === "checked" ? state.messages : [];
  const errors = messages.filter((m) => m.severity === "error").length;
  const clean = state.kind === "checked" && messages.length === 0;
  const label =
    state.kind === "checked" ? (errors > 0 ? "Compile error" : messages.length > 0 ? "Warning" : "No problems") : "";

  return (
    <div className="flex flex-col gap-4">
      {why && (
        <p className="m-0 rounded-md border border-line bg-panel px-3.5 py-2 text-[14px] text-muted">
          The compiler checks every change to this sample, but the playground can&apos;t run it as{" "}
          <code>kavach run</code> does: {why}.
        </p>
      )}
      <div className="flex flex-wrap items-center gap-2">
        {starters.map((s) => (
          <button
            key={s.name}
            type="button"
            onClick={() => setSource(s.code)}
            className="rounded-full border border-line bg-panel px-3.5 py-1.5 text-[13.5px] font-semibold text-muted hover:text-ink"
          >
            {s.name}
          </button>
        ))}
      </div>

      <div className="code-window overflow-hidden rounded-[10px] border border-code-line bg-code-bg shadow-[0_10px_30px_-12px_rgba(0,0,0,0.55)]">
        {/* The editor window's title bar, as every code window on the site. */}
        <div className="flex items-end gap-3 border-b border-code-line bg-[var(--term-bar)] pl-3.5 pr-2 max-sm:pl-2">
          <span className="flex gap-2 self-center py-2.5 max-sm:hidden" aria-hidden="true">
            <span className="h-3 w-3 rounded-full bg-[var(--term-red)]" />
            <span className="h-3 w-3 rounded-full bg-[var(--term-yellow)]" />
            <span className="h-3 w-3 rounded-full bg-[var(--term-green)]" />
          </span>
          <span
            aria-hidden="true"
            className="-mb-px flex min-w-0 items-center rounded-t-md border border-b-0 border-code-line border-t-accent bg-code-bg px-3 py-1.5 font-mono text-xs text-code-ink"
          >
            {FILE}
          </span>
          <span className="flex-1" />
          <span className="shrink-0 self-center py-1.5 pr-1.5 font-mono text-[11px] text-code-soft max-sm:hidden">
            edit me
          </span>
          <button
            type="button"
            onClick={running ? stop : () => void onRun()}
            disabled={!running && (state.kind === "missing" || state.kind === "loading")}
            className="mb-1.5 shrink-0 self-center rounded-md border border-code-line px-3 py-1 font-mono text-xs font-semibold text-code-ink hover:border-accent disabled:opacity-50"
          >
            {running ? "■ Stop" : "▶ Run"}
          </button>
        </div>

        {/* The code: numbered lines, grammar colors behind, the caret on a see-through textarea in front. */}
        <div className={`flex py-3.5 ${mono}`}>
          <div
            aria-hidden="true"
            className="mr-4 w-9 shrink-0 select-none border-r border-code-line pr-2 text-right text-code-soft opacity-65"
          >
            {Array.from({ length: lines }, (_, i) => (
              <div key={i}>{i + 1}</div>
            ))}
          </div>
          {/* The textarea owns the scrolling; the colored layer under it follows. */}
          <div className="relative min-w-0 flex-1 overflow-hidden">
            <div ref={preRef} className="overflow-hidden">
              <pre aria-hidden="true" className="code-body pointer-events-none m-0 min-h-[1.8em] w-max min-w-full bg-transparent pr-4">
                {colored ? (
                  <code dangerouslySetInnerHTML={{ __html: colored.replace(/^<pre[^>]*><code[^>]*>/, "").replace(/<\/code><\/pre>\s*$/, "") }} />
                ) : (
                  <code style={{ color: "#e7e0d4" }}>{source}</code>
                )}
                {"\n"}
              </pre>
            </div>
            <textarea
              value={source}
              onChange={(e) => setSource(e.target.value)}
              onKeyDown={onKeyDown}
              onScroll={(e) => {
                if (preRef.current) preRef.current.scrollLeft = e.currentTarget.scrollLeft;
              }}
              spellCheck={false}
              autoCapitalize="off"
              autoCorrect="off"
              wrap="off"
              aria-label="Kavach program (checked as you type)"
              className={`absolute inset-0 h-full w-full resize-none overflow-auto whitespace-pre border-0 bg-transparent pr-4 text-transparent caret-[#e7e0d4] outline-none ${mono}`}
            />
          </div>
        </div>

        {/* Standard input for a run: what the program reads with read_line. */}
        <details className="border-t border-code-line bg-[var(--term-bar)] font-mono text-xs text-code-soft">
          <summary className="cursor-pointer px-3.5 py-1.5 uppercase tracking-wider">Input{stdin && " ·"}</summary>
          <textarea
            value={stdin}
            onChange={(e) => setStdin(e.target.value)}
            rows={3}
            spellCheck={false}
            aria-label="Standard input: what the program reads when it runs"
            placeholder="Text the program reads when it runs"
            className={`block w-full resize-y border-0 border-t border-code-line bg-code-bg px-3.5 py-2 text-code-ink outline-none ${mono}`}
          />
        </details>

        {/* The terminal, exactly as the site's code windows show one. */}
        <div role="group" aria-label="Terminal" className="border-t border-code-line bg-[var(--term-bg)]">
          <div
            aria-hidden="true"
            className="flex items-center overflow-hidden whitespace-nowrap border-b border-code-line pr-3.5 font-mono text-[11px] uppercase tracking-wider"
          >
            <span className="w-[3.25rem] shrink-0" />
            <span className="flex items-center gap-1.5 py-1.5 pr-4 text-code-soft">
              Problems
              {messages.length > 0 && (
                <span
                  className={`rounded-full px-1.5 text-[10px] font-bold text-[var(--term-bg)] ${errors > 0 ? "bg-[var(--term-red)]" : "bg-[var(--term-yellow)]"}`}
                >
                  {messages.length}
                </span>
              )}
            </span>
            <span className="border-b-2 border-accent py-1.5 text-code-ink">Terminal</span>
            <span className="flex-1" />
            <span
              className={`whitespace-nowrap pl-3 max-sm:hidden ${errors > 0 ? "text-[var(--term-red)]" : messages.length > 0 ? "text-[var(--term-yellow)]" : "text-code-soft"}`}
            >
              {label}
            </span>
          </div>
          <div aria-live="polite" className="flex py-3 font-mono text-[13px] leading-[1.7] max-sm:text-[12.5px]">
            <div aria-hidden="true" className="mr-4 flex w-9 shrink-0 justify-end border-r border-code-line pr-2">
              <span className="flex h-[1.7em] items-center">
                {errors > 0 ? (
                  <span className="flex h-3.5 w-3.5 items-center justify-center rounded-full bg-[var(--term-red)] text-[9px] font-bold leading-none text-[var(--term-bg)]">
                    ✕
                  </span>
                ) : (
                  <span className="h-2.5 w-2.5 rounded-full border-2 border-[var(--term-green)]" />
                )}
              </span>
            </div>
            <div className="min-w-0 flex-1 pr-4">
              <p className="m-0">
                <span aria-hidden="true" className="select-none font-bold text-[var(--term-green)]">
                  ${" "}
                </span>
                <span className="font-semibold text-code-ink">kavach {shown ? "run" : "check"} {FILE}</span>
              </p>
              {shown && <RunOutput run={shown} />}
              {!shown && state.kind === "loading" && <p className="m-0 text-code-soft">loading the compiler…</p>}
              {!shown && state.kind === "missing" && (
                <p className="m-0 text-[var(--term-yellow)]">
                  the engine isn&apos;t built here yet: run `npm run playground` in website/
                </p>
              )}
              {!shown && state.kind === "broken" && <p className="m-0 text-[var(--term-red)]">the check failed: {state.why}</p>}
              {!shown && clean && (
                <p className="m-0 text-[var(--term-green)]">✓ no errors, no warnings — the program checks clean</p>
              )}
              {!shown && messages.length > 0 && (
                <pre tabIndex={0} className="m-0 overflow-x-auto whitespace-pre text-[var(--term-out)]">
                  {messages
                    .flatMap((m) => m.rendered.trimEnd().split("\n"))
                    .map((line, i) => (
                      <span key={i} className={`block ${lineColor(line)}`}>
                        {line || " "}
                      </span>
                    ))}
                </pre>
              )}
            </div>
          </div>
        </div>

        {/* The status bar, with the first problem's place like an editor shows it. */}
        <div
          aria-hidden="true"
          className="flex justify-between border-t border-code-line bg-[var(--term-bar)] px-3.5 py-1 font-mono text-[11px] text-code-soft"
        >
          <span>Kavach</span>
          <span>
            {messages.length > 0 && `${errors} ✕ · line ${lineOf(source, messages[0].start)} · `}
            {lines} {lines === 1 ? "line" : "lines"} · UTF-8
          </span>
        </div>
      </div>
    </div>
  );
}
