import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";
import { WhatIsTested } from "./tested-table";

// Contracts: require, what each build checks (spec 7.4), and where
// contracts are written (spec 7.8). The other contract pages are in
// contracts.tsx.

const SPEC = "docs/spec/07-contracts.md";
const TESTS = "tests/conformance/07-contracts";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";
const releaseWarnings = loadProject("projects/release-warnings", ["src/main.kav"]);

export const requireDoc: LessonDoc = {
  lead: "require states what callers must make true. A call that breaks it stops the program, naming the rule.",
  simple: <><C>require</C> is like the sign at a fair ride: &quot;you must be this tall&quot;. If a caller doesn&apos;t meet it, the program stops and names the rule, and sometimes Kavach spots it before the program even runs.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="contracts/require.panics" />
      <P>
        In the terminal, the panic&apos;s next line says where: <C>at require.panics.kav:2</C>, the line of the{" "}
        <C>require</C>, in the form every panic uses, and the lines under it{" "}
        <Link href="/docs/errors/panics/#the-calls-that-led-to-it">the calls that led there</Link>. The page shows only
        the first line.
      </P>
      <P>
        After the contract come its values, <C>(hours = 0.0)</C>, in <C>kavach run</C>, <C>kavach run --native</C>{" "}
        and <C>kavach build --debug</C>, where a person looks for the mistake. <C>kavach build</C> and{" "}
        <C>--release</C> show the contract alone, as a program in use may hold data its log shouldn&apos;t:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The values are the contract&apos;s names, their fields and lengths, each once, in the order written: <C>amount</C>, <C>self.balance</C>, <C>items.len()</C>.</li>
        <li>Numbers, text, dates and plain variants are shown. A list, a dict or a record may be long, and is left out.</li>
        <li>A value stays on one line, and past 200 characters it is cut with <C>…</C>. A contract about a secret shows no values.</li>
      </ul>
      <SrcRef file="docs/spec/07-contracts.md" line={140} label="spec 7 · the values of a failed contract" />
      <H2>Found before it runs</H2>
      <P>
        When the compiler knows what a call passes (a literal, a <C>const</C> set to one, or a <C>let</C> set to one
        with nothing in between that may change it), a call that would always break a <C>require</C> is a compile error,
        with the contract and the value:
      </P>
      <Ex name="contracts/require-known.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>half(10)</C> keeps the rule, so only the second call is refused.</li>
        <li>Decimals count too: <C>speed(120.0, -2.0)</C> against <C>require hours &gt; 0.0</C> is refused the same way. Whole numbers compare exactly; anything with a decimal compares as <C>Float</C>.</li>
        <li>A <C>require</C> with parts joined by <C>and</C> has each part checked, and the message names every value involved.</li>
        <li>A literal default that the call leaves out is a known argument too (below).{" "}<SrcRef file={`${TESTS}/a-left-out-literal-default-is-a-known-argument.kav`} label="tested" /></li>
        <li>A call through a function value is checked only while running, even when the value is known: <C>const f = half</C>, then <C>f(-4)</C>, compiles and panics.</li>
        <li>
          Standard-library contracts count too, even those that compare two parameters or call a check of the
          library&apos;s own, whenever every argument the <C>require</C> reads is known. When one is broken while the
          program runs, the panic names the line of the call.
        </li>
        <li>In a generic function, a <C>require</C> that does more than compare a parameter with a number is checked only while running, as the type may be known only at each call.</li>
        <li>A value the compiler can&apos;t know, read from input or worked out in a loop as in <C>speed</C> above, is still checked when the program runs.</li>
      </ul>
      <P>
        A <C>require</C> may compare two parameters, or call a function of your own. Then it is checked when every
        parameter it reads is known:
      </P>
      <Ex name="contracts/require-both.fails" />
      <Ex name="contracts/require-any.fails" />
      <P>
        Your own methods are checked the same way. Only a <C>require</C> that reads <C>self</C> waits for the run:
      </P>
      <Ex name="contracts/require-method.fails" />
      <P>
        Only a certain failure is an error. What an <C>if</C>, a <C>while</C>, a <C>match</C>, <C>and</C>, <C>or</C> or{" "}
        <C>??</C> tests counts as unknown in the code it decides about, since the test may be what keeps that code
        safe. This compiles, even though <C>people</C> is 0:
      </P>
      <Ex name="contracts/known-guarded" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={200} symbol="7.7 A call that always breaks a contract" label="spec 7.7 · a call that always breaks a contract" />
        <SrcRef file="compiler/checker/src/always_panics/contracts.rs" line={273} symbol="fn call" label="the check" />
        <SrcRef file="docs/decisions/0282-certain-failures-are-compile-errors.md" label="decision 0282" />
        <SrcRef file={`${TESTS}/a-known-call-breaks-a-require-of-two-parameters.kav`} label="two parameters, tested" />
        <SrcRef file={`${TESTS}/a-known-call-breaks-a-require-of-any-kind.kav`} label="any require, tested" />
        <SrcRef file={`${TESTS}/a-method-call-that-always-breaks-a-require.kav`} label="methods, tested" />
        <SrcRef file={`${TESTS}/code-a-test-guards-is-no-certain-failure.kav`} label="guarded code, tested" />
      </div>
      <P>
        A <C>for</C> over a range of known numbers passes its first and last values, when nothing in its body can leave
        early. The message names the first value that breaks the rule:
      </P>
      <Ex name="contracts/require-loop.fails" />
      <P>Here <C>half</C>&apos;s default, <C>-4</C>, breaks its <C>require</C>, so <C>half()</C> is refused:</P>
      <Ex name="contracts/require-default.fails" />
      <Ex name="contracts/require-std-two.fails" />
      <P>Whatever a standard <C>require</C> calls, even <C>all</C> over a list, it is checked while compiling when every argument it reads is known:</P>
      <Ex name="contracts/require-std-list.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={234} label="spec 7.7 · the standard library" />
        <SrcRef file={`${TESTS}/a-standard-library-require-is-checked-whatever-it-calls.kav`} label="whatever it calls, tested" />
      </div>
      <H2>A contract only reads</H2>
      <P>
        A contract checks; it never changes anything. A check that changed what it checks would hide the change, so
        a call that changes a value, such as <C>pop</C>, is a compile error in <C>require</C>, <C>ensure</C> and{" "}
        <C>invariant</C>:
      </P>
      <Ex name="contracts/pure.fails" />
      <P>
        Nor may a contract use a capability. A function value could do anything the code that made it could, so a
        contract may call one only when its type says it uses nothing at all: <C>uses ()</C>, which rules out even
        the package&apos;s default capabilities:
      </P>
      <Ex name="contracts/fn-value-pure.fails" />
      <P>With <C>uses ()</C> in its type, the call is allowed, and a lambda that prints can&apos;t be given:</P>
      <Ex name="contracts/fn-value-pure" />
    </>
  ),
};

export const checkedDoc: LessonDoc = {
  lead: "Every command checks every contract while a program runs, except kavach build --release: it keeps the contracts of pub functions and every invariant.",
  simple: <>While you build and test, Kavach checks every contract, like a teacher checking every step of homework. A release build, the one you ship, checks less and runs faster: only the functions others can call, and the always-true rules.</>,
  minutes: 4,
  body: (
    <>
      <Table
        header={["Build", "What it checks while running"]}
        rows={[
          ["`kavach run`, `kavach run --native`, `kavach test`, `kavach build`", "every contract"],
          ["`kavach build --release`", "the `require` and `ensure` of `pub` functions and methods, and every invariant"],
        ]}
      />
      <P>
        So a broken contract shows up while you develop and test. Here a release build leaves out <C>share</C>&apos;s{" "}
        <C>require</C>, and keeps <C>refund</C>&apos;s, as other modules can call it:
      </P>
      <SpecCode file="07-contracts.md" number="7.4" text="fn share(total: Int, people: Int) -> Int" />
      <H2>Choosing what a release build checks</H2>
      <SpecCode file="07-contracts.md" number="7.4" text="[build.release]" name="kavach.toml" lang="toml" />
      <Table
        header={["`contracts`", "What `kavach build --release` checks"]}
        rows={[
          ["`\"all\"`", "every contract, as `kavach build` does"],
          ["`\"public\"`, the default", "the `require` and `ensure` of `pub` functions and methods, and every invariant"],
          ["`\"none\"`", "only invariants"],
        ]}
      />
      <ul className={list}>
        <li>Invariants are always checked. A program can <C>catch</C> an <Link href="/docs/errors/contracts/invariant/">invariant</Link>&apos;s error, so leaving it out would change what the program does.</li>
        <li>A contract only reads values: it can&apos;t change anything or use a capability. So checking it never changes what the program does.</li>
        <li>Broken calls the compiler can see are errors before any build: see <Link href="/docs/errors/contracts/require/#found-before-it-runs">Found before it runs</Link>.</li>
      </ul>
      <H2>A release build stops on warnings</H2>
      <P>
        Every other command prints warnings and goes on. <C>kavach build --release</C> stops on one, ends with exit
        code 1, and writes no program:
      </P>
      <CodeBlock code={releaseWarnings.files[0].code} file="src/main.kav" />
      <Terminal session={releaseWarnings.output ?? ""} />
      <P>
        Fix the warning, or write <C>warnings = &quot;allow&quot;</C> under <C>[build.release]</C> in{" "}
        <C>kavach.toml</C> to let warnings through.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={105} symbol="7.4 How contracts are checked" label="spec 7.4 · how contracts are checked" />
        <SrcRef file="docs/spec/12-maintainability.md" label="spec 12.7 · no warnings in release builds" />
        <SrcRef file="docs/decisions/0258-debug-and-release-builds.md" label="decision 0258" />
        <SrcRef file="tools/cli/tests/release.rs" line={94} symbol="fn each_build_checks_the_contracts_it_says" label="contracts in each build, tested" />
        <SrcRef file="tools/cli/tests/release.rs" line={137} symbol="fn a_warning_stops_a_release_build" label="warnings, tested" />
      </div>
    </>
  ),
};

export const contractPlacesDoc: LessonDoc = {
  lead: "require and ensure go in a function's signature, before its {. invariant goes in a record type, after its fields. Anywhere else, a contract is a compile error.",
  simple: <>The rules of a game are printed on the box, not hidden between the pieces. Contracts are the same: they stand at the top of a function or at the end of a type, where every reader finds them.</>,
  minutes: 3,
  before: ["errors/contracts"],
  body: (
    <>
      <Table
        header={["Contract", "Where it goes"]}
        rows={[
          ["`require`", "in the signature, after `->`, `!` and `uses`, before `ensure`"],
          ["`ensure`", "in the signature, after `require`"],
          ["`example`", "last in the signature, before the body's `{`"],
          ["`invariant`", "in a record type's body, after its fields"],
        ]}
      />
      <H2>Not inside a body</H2>
      <P>A contract is for the reader of the signature. Inside a body, the check is an <C>assert</C>, and the message says so:</P>
      <Ex name="contracts/in-body.fails" />
      <H2>In one order</H2>
      <P>A clause in the wrong order around a <C>require</C> or <C>ensure</C> is refused, so every signature reads the same way:</P>
      <Ex name="contracts/out-of-order.fails" />
      <H2>Not on a method with no body</H2>
      <P>
        An <Link href="/docs/types/interfaces/">interface</Link> or a capability may name a method and leave its body to
        others. A contract there would never be checked, so write it on each method that implements it:
      </P>
      <Ex name="contracts/no-body.fails" />
      <ul className={list}>
        <li>The same holds for an <C>example</C> there.</li>
        <li>An <C>invariant</C> before a field, or inside a function, is refused too.</li>
        <li>A <Link href="/docs/types/unions/">union</Link> has no body, so it has no invariant. A <Link href="/docs/functions/lambdas/">lambda</Link> has no contracts: make it a named function to give it one.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={278} symbol="7.8 Where contracts go" label="spec 7.8 · where contracts go" />
        <SrcRef file="compiler/parser/src/items.rs" line={254} symbol="fn methods" label="the check for a method with no body" />
      </div>
      <WhatIsTested number="7.8" />
    </>
  ),
};
