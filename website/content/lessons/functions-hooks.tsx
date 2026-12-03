import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { WhatIsTested } from "./tested-table";

// ---------- Hooks ----------
//
// Spec 3.11: `hook fn` marks a function whose call sites the compiler
// numbers; site_id() gives the running call's id; a call that may not run
// exactly once each time its code runs is a compile error.

const SPEC = "docs/spec/03-functions.md";
const TESTS = "tests/conformance/03-functions";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const hooksDoc: LessonDoc = {
  lead: "A hook is a function that keeps something for the place it is called from, such as a UI component's state. The compiler gives each place a stable id, and refuses a call that might not run every time.",
  simple: <>Think of seats in a theatre, each with a number. A hook is a seat: wherever it appears in your code, it gets its own number, and it keeps that number every time the code runs. For that to work, the seat can&apos;t appear on some nights and vanish on others, so a hook can&apos;t sit inside an <C>if</C> or a loop.</>,
  minutes: 6,
  before: ["functions/functions", "functions/lambdas"],
  body: (
    <>
      <P>
        <C>hook</C> goes before <C>fn</C>. Inside a hook, <C>site_id()</C> gives the id of the place it was called
        from, an <C>Int</C>. Here <C>header</C> calls the hook in two places, so they get two ids, and they get the
        same two ids each time <C>header</C> runs:
      </P>
      <Ex name="functions/hook" />
      <ul className={list}>
        <li><C>hook</C> comes after <C>pub</C>: <C>pub hook fn use_state&lt;T&gt;(first: T) -&gt; Shared&lt;T&gt;</C>. It is a keyword only before <C>fn</C>.</li>
        <li>Only a top-level function can be a hook, and <C>main</C> can&apos;t be one, as nothing in the program calls it.</li>
        <li><C>site_id</C> is in the prelude, so it needs no <C>use</C>. Only a hook&apos;s own body may call it.</li>
      </ul>
      <P>
        These are React&apos;s rules of hooks. React checks them with a lint tool, or finds a broken one when the
        program runs. Kavach checks them when the program is compiled.
      </P>
      <H2>Where a hook may be called</H2>
      <P>
        In the straight-line code of any function, test or top-level code. A call inside an <C>if</C> branch might
        run on one call and not the next, so it is refused, and the help line says where to call it instead:
      </P>
      <Ex name="functions/hook-in-if.fails" />
      <P>The same holds inside a lambda, which may run any number of times:</P>
      <Ex name="functions/hook-in-lambda.fails" />
      <ul className={list}>
        <li>Refused: inside an <C>if</C> or <C>if let</C> branch, a <C>match</C> arm, a <C>for</C> or <C>while</C> loop (a <C>while</C>&apos;s condition too), a lambda or a <C>spawn</C>.</li>
        <li>Refused too: in a contract, an <C>example</C> or a parameter&apos;s default. Call it in the body.</li>
        <li>Allowed: an <C>if</C>&apos;s condition, a <C>match</C>&apos;s value and a <C>for</C>&apos;s list, as each runs once.</li>
      </ul>
      <Ex name="functions/hook-in-condition" />
      <H2>A hook isn&apos;t a function value</H2>
      <P>A value could be called in a loop, so a hook can&apos;t become one, as a function with <C>inout</C> parameters can&apos;t:</P>
      <Ex name="functions/hook-value.fails" />
      <P><C>site_id()</C> outside a hook is refused too. To use the id in a lambda inside a hook, keep it in a <C>const</C> first:</P>
      <Ex name="functions/site-id-outside.fails" />
      <H2>How the ids are made</H2>
      <ul className={list}>
        <li>The compiler numbers the places where hooks are called: 1, 2, 3 and on, in the order they are written in the program.</li>
        <li>A hook called from code that isn&apos;t a hook has its call&apos;s number as its id.</li>
        <li>A hook called from another hook, whose id is <C>outer</C>, has <C>outer * 1_000_003 + n</C>, where <C>n</C> is its call&apos;s number, wrapping on overflow. So a hook inside a hook has a different id for each place the outer hook is called from.</li>
        <li>The same program gives the same ids on every run, in <C>kavach run</C> and in native code.</li>
      </ul>
      <Ex name="functions/hook-in-hook" />
      <Note>
        Not checked yet: a hook call that may be skipped without an <C>if</C> (after an early <C>return</C>, on the
        right of <C>and</C>, <C>or</C> or <C>??</C>, or in a <C>catch</C> handler); and a function that isn&apos;t a hook,
        calls one, and is itself called in a loop, which gives the hook the same id each round. An added hook call
        changes the ids of the calls after it, so state kept by id doesn&apos;t reliably survive{" "}
        <Link href="/docs/tools/the-kavach-command/watch-and-hot/">--hot</Link>. Hook methods and keyed hooks are
        not part of this version.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={304} label="spec 3.11 · hooks" />
        <SrcRef file="docs/decisions/0161-hooks-marked-and-checked.md" label="decision 0161" />
        <SrcRef file="compiler/checker/src/hooks.rs" line={52} symbol="fn check_hooks" label="where a hook may be called" />
        <SrcRef file="compiler/checker/src/hooks.rs" line={18} symbol="SITE_STEP" label="the ids" />
        <SrcRef file="compiler/interp/src/hooks.rs" line={16} symbol="fn hook_site" />
        <SrcRef file="compiler/lower/src/lower_hooks.rs" line={18} symbol="fn site_arg" label="in native code" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-hook-cant-be-called-under-if.kav`} label="under if, tested" />
        <SrcRef file={`${TESTS}/a-hook-cant-be-called-in-a-loop.kav`} label="in a loop, tested" />
        <SrcRef file={`${TESTS}/a-hook-in-a-hook-combines-the-ids.kav`} label="a hook in a hook, tested" />
        <SrcRef file={`${TESTS}/a-hook-call-keeps-its-id-each-run.kav`} label="same id each run, tested" />
      </div>
      <WhatIsTested number="3.11" />
    </>
  ),
};
