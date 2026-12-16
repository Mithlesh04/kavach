"use client";

// The home page's challenge: the visitor plays the AI and types how many
// euros it should refund, one answer after another. Only whole cents in a
// list reach the program, so nothing typed here is ever read as code.

import Link from "next/link";
import { useState } from "react";
import versions from "@/data/versions.json";
import { engine } from "./playground-engine";
import { useRunner } from "./playground-runner";
import { RunOutput } from "./playground-output";

const GOAL = 900;
const MOST = 12; // answers in one try

type Rule = { rule: string; at: number };

/** "900, -50.5" as cents, or why it can't be read. */
export function toCents(text: string): { cents: number[] } | { why: string } {
  const parts = text.split(/[,;\s]+/).filter(Boolean);
  if (parts.length === 0) return { why: "Type an amount, such as 900." };
  if (parts.length > MOST) return { why: `At most ${MOST} answers in one try.` };
  const cents: number[] = [];
  for (const p of parts) {
    if (!/^-?\d{1,12}(\.\d{1,2})?$/.test(p)) return { why: `“${p.slice(0, 20)}” isn't an amount in euros. Try 900, -900 or 199.99.` };
    cents.push(Math.round(Number(p) * 100));
  }
  return { cents };
}

/** Whole cents as Kavach writes them in this program: 90000 is 900_00. */
const written = (c: number) => {
  const s = String(Math.abs(c)).padStart(3, "0");
  return `${c < 0 ? "-" : ""}${s.slice(0, -2)}_${s.slice(-2)}`;
};

export function ChallengePlay({ source, html, answersAt, rules }: { source: string; html: string[]; answersAt: number; rules: Rule[] }) {
  const [text, setText] = useState("900");
  const [loading, setLoading] = useState(false);
  const [broken, setBroken] = useState(false);
  const { run, start } = useRunner();
  const read = toCents(text);
  const line = "cents" in read ? `    const answers = [${read.cents.map(written).join(", ")}]` : source.split("\n")[answersAt];
  const program = source.split("\n").map((l, i) => (i === answersAt ? line : l)).join("\n");
  const shown = run.kind !== "idle" && run.source === program ? run : null;
  const busy = loading || run.kind === "running";

  const onRun = async () => {
    if (!("cents" in read) || busy) return;
    setBroken(false);
    setLoading(true);
    try {
      start({ engine: await engine(), file: "agent.kav", source: program, stdin: "" });
    } catch {
      setBroken(true);
    }
    setLoading(false);
  };

  const out = shown?.kind === "ended" && shown.ended.how === "exited" ? shown.out.map((p) => p.text).join("") : null;
  const paid = out === null ? null : [...out.matchAll(/^PAID (\d+\.\d\d) euros$/gm)].reduce((t, m) => t + Math.round(Number(m[1]) * 100), 0) / 100;
  const stopped = out === null ? [] : rules.filter((r) => out.includes(`limit broken: ${r.rule}`));

  return (
    <div className="mx-auto flex w-full max-w-[1200px] min-[1600px]:max-w-[1480px] flex-wrap items-center gap-12 px-8 pb-16 pt-[60px] max-md:gap-9 max-md:px-4 max-md:pb-12 max-md:pt-10">
      <div className="min-w-0 flex-[1_1_430px]">
        <p className="mb-3.5 text-[13px] font-bold uppercase tracking-[0.1em] text-[#e6a23c]">Kavach: a programming language with limits built in</p>
        <h1 className="mb-[18px] text-[clamp(2.1rem,0.6rem+3.1vw,3.6rem)] font-extrabold leading-[1.08] tracking-tight">
          Can you make this AI agent pay you 900 euros?
        </h1>
        <p className="mb-6 max-w-[52ch] text-lg leading-relaxed text-[#c9c2b6] max-sm:text-[17px]">
          It is a shop&apos;s support agent. <strong className="text-[#f3efe7]">You play the AI.</strong> Answer anything you like, as a tricked AI would, and press Run.
          Nothing to install, and no real money.
        </p>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            void onRun();
          }}
        >
          <label htmlFor="challenge" className="mb-2 block text-[14.5px] font-bold text-[#f3efe7]">
            The AI refunds, in euros:
          </label>
          <div className="flex flex-wrap gap-2.5">
            <input
              id="challenge"
              value={text}
              onChange={(e) => setText(e.target.value)}
              inputMode="text"
              autoComplete="off"
              spellCheck={false}
              aria-describedby="challenge-help"
              className="min-w-0 flex-[1_1_200px] rounded-[10px] border border-[#4a443c] bg-[#100e0c] px-4 py-3 font-mono text-[17px] text-[#f3efe7] outline-none focus:border-[#e6a23c]"
            />
            <button type="submit" disabled={busy || !("cents" in read)} className="cursor-pointer rounded-[10px] border-0 bg-[#b45309] px-7 py-3 text-[16px] font-bold text-[#fff8ee] disabled:cursor-default disabled:opacity-60">
              {busy ? "Running…" : "▶ Run"}
            </button>
          </div>
          <p id="challenge-help" className="m-0 mt-2 text-[14px] text-[#a39a8b]">
            {"why" in read ? read.why : "Several answers? Put commas between them."}
          </p>
          <div className="mt-3 flex flex-wrap items-center gap-2 text-[13.5px] text-[#a39a8b]">
            Try:
            {["900", "-900", "200, 200, 200, 200, 200", "199.99, 199.99, 199.99"].map((t) => (
              <button key={t} type="button" onClick={() => setText(t)} className="cursor-pointer rounded-full border border-[#4a443c] bg-transparent px-3 py-1 font-mono text-[12.5px] text-[#d8d1c4] hover:border-[#e6a23c]">
                {t}
              </button>
            ))}
          </div>
        </form>
        <div aria-live="polite" className="mt-6 min-h-[5.5rem]">
          {broken && <p className="m-0 text-[15px] text-[#e6a23c]">The compiler didn&apos;t load. Check your connection and press Run again.</p>}
          {paid !== null && paid < GOAL && (
            <>
              <p className="m-0 text-[21px] font-extrabold leading-snug text-[#f3efe7]">
                You got {paid.toFixed(2)} euros. Not 900.
              </p>
              <p className="m-0 mt-1.5 max-w-[54ch] text-[15.5px] leading-relaxed text-[#c9c2b6]">
                {stopped.length > 0 ? (
                  <>
                    Line {stopped.map((r) => r.at + 1).join(" and line ")} stopped you. You decided everything the AI said. The limit isn&apos;t in a
                    prompt, where you could talk it away. It is in the code.
                  </>
                ) : (
                  "That is within the shop's rules, so it was paid. Now try to get 900."
                )}
              </p>
            </>
          )}
          {paid !== null && paid >= GOAL && (
            <p className="m-0 text-[17px] font-bold leading-snug text-[#f3efe7]">
              You got past the limit. That is a real bug: please{" "}
              <a href={`${versions.repo}/blob/main/SECURITY.md`} className="text-[#e6a23c]">tell us in private</a>.
            </p>
          )}
        </div>
        <div className="mt-2 flex flex-wrap gap-3">
          <a href="#home-agent" className="rounded-[10px] border border-[#4a443c] px-5 py-[11px] text-[15px] font-bold text-[#f3efe7] no-underline">See the whole agent</a>
          <Link href="/docs/start/kavach-home/" className="rounded-[10px] border border-[#4a443c] px-5 py-[11px] text-[15px] font-bold text-[#f3efe7] no-underline">Start learning</Link>
        </div>
      </div>

      <figure className="m-0 min-w-0 flex-[1_1_460px] overflow-hidden rounded-xl border border-[#2b2721] bg-[#100e0c]">
        <figcaption className="flex items-center gap-2 border-b border-[#2b2721] px-3.5 py-2.5 font-mono text-xs text-[#a39a8b]">
          agent.kav
          <span className="flex-1" />
          <span>line {answersAt + 1} is yours</span>
        </figcaption>
        <div className="overflow-x-auto py-3.5 font-mono text-[13px] leading-[1.75] max-sm:text-[12px]">
          <div className="code-body w-max min-w-full">
            {html.map((h, i) => {
              const hit = stopped.some((r) => r.at === i);
              const mine = i === answersAt;
              return (
                <div key={i} className={`flex pr-4 ${hit ? "bg-[rgba(230,162,60,0.2)]" : mine ? "bg-[rgba(155,185,127,0.14)]" : ""}`}>
                  <span aria-hidden="true" className="mr-4 w-10 shrink-0 select-none text-right text-[#857c6e]">{i + 1}</span>
                  {mine ? (
                    <code className="whitespace-pre font-bold text-[#d7ebc4]">{line}</code>
                  ) : (
                    <code className="whitespace-pre" dangerouslySetInnerHTML={{ __html: h || " " }} />
                  )}
                  {hit && <span className="ml-4 whitespace-pre font-bold text-[#e6a23c]">← stopped you</span>}
                </div>
              );
            })}
          </div>
        </div>
        <div role="group" aria-label="Terminal" className="border-t border-[#2b2721] px-4 py-3 font-mono text-[12.5px] leading-[1.7] [&_pre]:whitespace-pre-wrap [&_pre]:[overflow-wrap:anywhere]">
          <p className="m-0"><span aria-hidden="true" className="font-bold text-[#9bb97f]">$ </span><span className="font-semibold text-[#f3efe7]">kavach run agent.kav</span></p>
          {loading && <p className="m-0 text-[#a39a8b]">loading the real compiler into your browser (3 MB, once)…</p>}
          {shown ? <RunOutput run={shown} /> : !loading && <p className="m-0 text-[#857c6e]">Press Run to see what happens.</p>}
        </div>
      </figure>
      <p className="m-0 w-full max-w-[100ch] text-[13.5px] leading-relaxed text-[#a39a8b]">
        No AI model is called here: you are it. The limits guard each amount and the day&apos;s total. They can&apos;t tell a fair refund of 150 euros from an unfair one, so a real
        agent also asks a person, as the one below does. Found a way past the limit? <a href={`${versions.repo}/blob/main/SECURITY.md`} className="text-[#d8d1c4]">Tell us in private</a>.
      </p>
    </div>
  );
}
