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
// exactly once each time its code runs is a compile error; a function
// that calls a hook is a hook too.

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
        from, an <C>Int</C>. Here <C>header</C> calls the hook in two places, so they get two ids. <C>header</C>{" "}
        calls a hook, so it is a hook too: each place <C>main</C> calls it gets an id, and the two calls inside get
        new ids for each one:
      </P>
      <Ex name="functions/hook" />
      <P>
        <C>3000010</C> is <C>3 * 1_000_003 + 1</C>: the first call of <C>header</C> is the third place a hook is
        called, and <C>use_label(&quot;title&quot;)</C> the first. How the ids are made is below.
      </P>
      <ul className={list}>
        <li><C>hook</C> comes after <C>pub</C>: <C>pub hook fn use_state&lt;T&gt;(first: T) -&gt; Shared&lt;T&gt;</C>. It is a keyword only before <C>fn</C>.</li>
        <li>Only a top-level function can be marked <C>hook</C>, and <C>main</C> can&apos;t be one, as nothing in the program calls it.</li>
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
        <li>Refused: inside an <C>if</C> or <C>if let</C> branch, a <C>match</C> arm, a <C>for</C> or <C>while</C> loop (a <C>while</C>&apos;s condition too), a lambda or a <C>spawn</C>. A call with a key may be in the branches and loops (<Link href="#a-key-for-each-item">below</Link>).</li>
        <li>Refused too: in a contract, an <C>example</C> or a parameter&apos;s default. Call it in the body.</li>
        <li>Allowed: an <C>if</C>&apos;s condition, a <C>match</C>&apos;s value and a <C>for</C>&apos;s list, as each runs once.</li>
      </ul>
      <Ex name="functions/hook-in-condition" />
      <P>
        An <C>if</C> or <C>for</C> item in a <Link href="/docs/collections/lists/">list literal</Link> counts as an{" "}
        <C>if</C> branch or a <C>for</C> loop. The first item in each list runs once, so it is allowed:
      </P>
      <Ex name="functions/hook-in-list-if.fails" />
      <Ex name="functions/hook-in-list-for.fails" />
      <SrcRef file={SPEC} line={321} symbol="item in a list literal" label="spec 3.11 · items of a list literal" />
      <H2>Calls that may be skipped</H2>
      <P>
        A call can be skipped without an <C>if</C> too. So these are refused as well: a call after an early{" "}
        <C>return</C>, <C>try</C> or <C>fail</C> in the same function, as each can leave before it; one on the right of{" "}
        <C>and</C>, <C>or</C> or <C>??</C>, which runs only sometimes; and one inside a <C>catch</C> handler, which
        runs only when the call fails:
      </P>
      <Ex name="functions/hook-after-return.fails" />
      <P>Call the hook before the <C>return</C>, keep its value in a <C>const</C>, and use that where you need it.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/hooks.rs" line={52} symbol="const RETURNED" label="the three places" />
        <SrcRef file={`${TESTS}/a-hook-cant-be-called-after-an-early-return.kav`} label="after return, tested" />
        <SrcRef file={`${TESTS}/a-hook-cant-be-called-on-the-right-of-and-or.kav`} label="and, or, ??, tested" />
        <SrcRef file={`${TESTS}/a-hook-cant-be-called-in-a-catch-handler.kav`} label="catch, tested" />
      </div>
      <H2>A function that calls a hook is a hook</H2>
      <P>
        It needs no <C>hook</C> mark: calling a hook makes it one. So its own callers follow the same rules, and it
        can&apos;t be called in a loop either:
      </P>
      <Ex name="functions/hook-caller.fails" />
      <ul className={list}>
        <li>Each place such a function is called gets an id, as a marked hook does, so the hooks it calls get other ids at each place. That is why <C>header</C> above gives new ids on each call.</li>
        <li><C>main</C> is the one exception: it isn&apos;t a hook, as nothing calls it. A method that calls a hook is one too (<Link href="#a-method-that-calls-a-hook">below</Link>).</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/hook_callers.rs" line={81} symbol="fn find_hooks" label="which functions are hooks" />
        <SrcRef file={`${TESTS}/a-function-that-calls-a-hook-is-a-hook.kav`} label="a caller is a hook, tested" />
        <SrcRef file={`${TESTS}/a-hooks-caller-gets-an-id-at-each-place.kav`} label="an id at each place, tested" />
      </div>
      <H2>A hook isn&apos;t a function value</H2>
      <P>A value could be called in a loop, so a hook can&apos;t become one, as a function with <C>inout</C> parameters can&apos;t:</P>
      <Ex name="functions/hook-value.fails" />
      <P><C>site_id()</C> outside a hook is refused too. To use the id in a lambda inside a hook, keep it in a <C>const</C> first:</P>
      <Ex name="functions/site-id-outside.fails" />
      <H2>How the ids are made</H2>
      <ul className={list}>
        <li>The compiler numbers the places where hooks are called: 1, 2, 3 and on, in the order they are written in the program.</li>
        <li>When one hook&apos;s call is inside another&apos;s argument, the inner one is numbered first, as it runs first: in <C>use_box(use_label(&quot;a&quot;))</C>, <C>use_label</C> is 1 and <C>use_box</C> 2.{" "}<SrcRef file={`${TESTS}/a-hook-in-another-hooks-argument-is-numbered-first.kav`} label="tested" /></li>
        <li>A hook called from code that isn&apos;t a hook has its call&apos;s number as its id.</li>
        <li>A hook called from another hook, whose id is <C>outer</C>, has <C>outer * 1_000_003 + n</C>, where <C>n</C> is its call&apos;s number, wrapping on overflow. So a hook inside a hook has a different id for each place the outer hook is called from.</li>
        <li>A call through the hook&apos;s module, <C>ui.use_label(&quot;a&quot;)</C>, is a place like a plain call.</li>
        <li>The same program gives the same ids on every run, in <C>kavach run</C> and in native code.</li>
      </ul>
      <Ex name="functions/hook-in-hook" />
      <SrcRef file={`${TESTS}/a-hook-called-through-its-module-gets-its-id/src/main.kav`} label="through its module, tested" />
      <H2>A key for each item</H2>
      <P>
        A hook called once per item, such as one row of a list, takes a key: <C>key:</C>, written as the call&apos;s
        last argument. Each key gets its own id at its place, so a call with a key may be inside a loop. The same key
        at the same place gives the same id, and shares what is kept for it:
      </P>
      <Ex name="functions/hook-key" />
      <ul className={list}>
        <li>The key is an <C>Int</C> or a <C>String</C>, such as an item&apos;s id.</li>
        <li>A call with a key may also be in an <C>if</C> or <C>if let</C> branch, a <C>match</C> arm, after an early <C>return</C>, <C>try</C> or <C>fail</C>, on the right of <C>and</C>, <C>or</C> or <C>??</C>, and in a <C>catch</C> handler: a call that is skipped or runs again can&apos;t take another key&apos;s id.</li>
        <li>A lambda, a <C>spawn</C>, a contract, an <C>example</C> and a parameter&apos;s default still can&apos;t call a hook, with a key or without.</li>
        <li>The key is worked out last, after the call&apos;s other arguments, as it is written last.</li>
        <li>The id is the XXH64 hash (seed 0) of the id the call would have without a key, as 8 bytes, followed by the key&apos;s bytes: <C>(Bytes.of&lt;Int&gt;(id) + k).xxhash64()</C>, where <C>k</C> is <C>Bytes.of&lt;Int&gt;(key)</C> for an <C>Int</C> and <C>key.bytes()</C> for a <C>String</C>. Two keys get the same id only if their hashes happen to be equal, which is rare.</li>
      </ul>
      <P>Any other type of key is refused:</P>
      <Ex name="functions/hook-key-type.fails" />
      <P>
        <C>key:</C> is only for a hook&apos;s call, so a call of any other function with it is refused, and a hook
        can&apos;t have a parameter named <C>key</C>:
      </P>
      <Ex name="functions/hook-key-not-hook.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={385} symbol="**Keys.**" label="spec 3.11 · keys" />
        <SrcRef file="compiler/checker/src/hook_keys.rs" line={53} symbol="fn check_keys" label="the checks" />
        <SrcRef file="compiler/interp/src/hooks.rs" line={41} symbol="to_le_bytes" label="the key's id" />
        <SrcRef file="compiler/lower/src/lower_hooks.rs" line={19} symbol="fn split_key" label="in native code" />
        <SrcRef file={`${TESTS}/a-hook-with-a-key-may-be-called-in-a-loop.kav`} label="in a loop, tested" />
        <SrcRef file={`${TESTS}/two-hook-calls-with-one-key-share-an-id.kav`} label="one key, one id, tested" />
        <SrcRef file={`${TESTS}/a-keys-id-is-the-xxhash-of-the-id-and-the-key.kav`} label="the hash, tested" />
        <SrcRef file={`${TESTS}/a-hooks-key-is-worked-out-last.kav`} label="worked out last, tested" />
        <SrcRef file={`${TESTS}/a-hooks-key-is-an-int-or-a-string.kav`} label="Int or String, tested" />
        <SrcRef file={`${TESTS}/a-key-is-only-for-a-hooks-call.kav`} label="only for a hook, tested" />
        <SrcRef file={`${TESTS}/a-hook-cant-have-a-parameter-named-key.kav`} label="no key parameter, tested" />
        <SrcRef file={`${TESTS}/a-hook-with-a-key-cant-be-called-in-a-lambda.kav`} label="not in a lambda, tested" />
      </div>
      <H2>A method that calls a hook</H2>
      <P>
        A method that calls a hook is a hook too, as a function is. Each place it is called, <C>row.shown_id()</C>{" "}
        or <C>Row.blank()</C>, gets its own id, and follows the rules above. With a key, it may be called in a loop:
      </P>
      <Ex name="functions/hook-method" />
      <ul className={list}>
        <li>The key is written as for a function: <C>r.shown_id(key: r.name)</C>.</li>
        <li>A call with <C>?.</C>, as in <C>row?.shown_id()</C>, is skipped when the value is <C>none</C>, so it needs a key.</li>
      </ul>
      <P>
        A call through an interface value, a type parameter&apos;s bound, or a call the language makes itself (such
        as <C>display</C> in a template) can&apos;t tell which method runs, so it couldn&apos;t give it an id. So a
        method that implements an interface&apos;s method, or a capability&apos;s, can&apos;t call a hook:
      </P>
      <Ex name="functions/hook-method-interface.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={349} symbol="A method that calls a hook is a hook" label="spec 3.11 · methods" />
        <SrcRef file={SPEC} line={368} symbol="A method that implements an interface can't call a hook" label="spec 3.11 · interface methods" />
        <SrcRef file="compiler/checker/src/hook_callers.rs" line={119} symbol="a method that implements an interface can't be one" label="the interface check" />
        <SrcRef file={`${TESTS}/a-method-that-calls-a-hook-is-a-hook.kav`} label="a method is a hook, tested" />
        <SrcRef file={`${TESTS}/a-hook-methods-caller-gets-an-id-at-each-place.kav`} label="an id at each place, tested" />
        <SrcRef file={`${TESTS}/a-hook-method-with-a-key-may-be-called-in-a-loop.kav`} label="with a key in a loop, tested" />
        <SrcRef file={`${TESTS}/a-hook-method-cant-be-called-with-a-question-dot.kav`} label="?. needs a key, tested" />
        <SrcRef file={`${TESTS}/a-method-that-implements-an-interface-cant-call-a-hook.kav`} label="interface methods, tested" />
      </div>
      <Note>
        Not checked yet: a hook call in the arguments of a <C>?.</C> call, which is skipped when the value is{" "}
        <C>none</C>. An added hook call changes the ids of the calls after it, so state kept by id doesn&apos;t
        reliably survive <Link href="/docs/tools/the-kavach-command/watch-and-hot/">--hot</Link>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={301} label="spec 3.11 · hooks" />
        <SrcRef file="docs/decisions/0161-hooks-marked-and-checked.md" label="decision 0161" />
        <SrcRef file="compiler/checker/src/hooks.rs" line={70} symbol="fn check_hooks" label="where a hook may be called" />
        <SrcRef file="compiler/checker/src/hooks.rs" line={22} symbol="SITE_STEP" label="the ids" />
        <SrcRef file="compiler/interp/src/hooks.rs" line={18} symbol="fn hook_site" />
        <SrcRef file="compiler/lower/src/lower_hooks.rs" line={35} symbol="fn site_arg" label="in native code" />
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
