import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProjectFiles } from "@/lib/samples";
import { Files, H2, P } from "./parts";

// ---------- Testing › Tests that reach C ----------
//
// Spec 11.2: an example or test block that reaches C can't run in the
// interpreter, so kavach test builds it as native code and runs each in
// a process of its own. The sample calls erf from C's math library, as
// the spec's example does.

const SPEC = "docs/spec/11-testing.md";
const cTests = loadProjectFiles("testing/c-tests");

export const testsReachingCDoc: LessonDoc = {
  lead: "An example or a test block that calls C runs in native code under kavach test. Its result joins the report like any other.",
  simple: <>Kavach&apos;s tester normally runs your code step by step, which can&apos;t call into C. So when a test needs C, Kavach builds a real program from it and runs that, then puts the answer in the same report.</>,
  minutes: 4,
  before: ["errors/testing/test-blocks", "other-languages/calling-c"],
  body: (
    <>
      <P>
        <C>error_function</C> calls <C>erf</C> from C&apos;s math library. Its <C>example</C> and the test{" "}
        <C>&quot;erf is odd&quot;</C> reach C:
      </P>
      <Files name="testing/c-tests" first={["src/main.kav"]} terminal={false} />
      <Terminal session={cTests.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>kavach test</C> runs each test in the interpreter first. One that reaches C, or raw memory, directly or through the functions it calls, stops at its first C call.</li>
        <li>Then it builds all of them as one native program, as <C>kavach build</C> builds, and runs each test in a process of its own. A panic, or a crash inside C, stops only that test.</li>
        <li>Their results join the report in their places, with the same lines and the same counts.</li>
        <li>A native test that runs past sixty times <C>time_budget</C> is stopped, and fails.</li>
      </ul>
      <H2>What native tests can&apos;t do yet</H2>
      <P>
        Native code has none of the <Link href="/docs/errors/testing/fakes/">fakes</Link> yet. Its output is captured,
        but nothing else real may be reached. So a test that reaches C and uses any capability but <C>Console</C> is not
        run, like <C>&quot;the table is saved&quot;</C> above. The clock and random numbers count too, and so does a
        capability given with <C>with</C>.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A test not run is listed with the reason, and it doesn&apos;t fail <C>kavach test</C>.</li>
        <li>Where native code can&apos;t be built, because there is no linker or C compiler, each of these tests is listed as not run, with why.</li>
        <li>Generated cases are still not made for a function that reaches C: it is listed as <C>not generated</C>. Its examples and <C>test</C> blocks check it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 11.2 · tests that reach C" />
        <SrcRef file="compiler/interp/src/run.rs" line={170} symbol="reached_native" label="set aside for native code" />
        <SrcRef file="tools/cli/src/native_tests.rs" line={28} symbol="fn run" label="the native runner" />
        <SrcRef file="tools/cli/src/native_tests.rs" line={167} symbol="fn no_fake" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={93} symbol="tests_that_reach_c_run_in_native_code" label="tested" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={155} symbol="without_a_linker_tests_that_reach_c_are_not_run" label="no linker, tested" />
      </div>
    </>
  ),
};
