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

const cTests = loadProjectFiles("testing/c-tests");

export const testsReachingCDoc: LessonDoc = {
  lead: "An example or a test block that calls C runs in native code under kavach test. Its result joins the report like any other.",
  simple: <>Kavach&apos;s tester normally runs your code step by step, which can&apos;t call into C. So when a test needs C, Kavach builds a real program from it and runs that, then puts the answer in the same report.</>,
  minutes: 4,
  before: ["errors/testing/test-blocks", "other-languages/calling-c"],
  body: (
    <>
      <P>
        <C>error_function</C> calls <C>erf</C> from C&apos;s math library. Its <C>example</C> and each test
        reach C:
      </P>
      <Files name="testing/c-tests" first={["src/main.kav"]} terminal={false} />
      <Terminal session={cTests.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>kavach test</C> runs each test in the interpreter first. One that reaches C, or raw memory, directly or through the functions it calls, stops at its first C call.</li>
        <li>Then it builds all of them as one native program, as <C>kavach build</C> builds, and runs each test in a process of its own. A panic, or a crash inside C, stops only that test.</li>
        <li>Their results join the report in their places, with the same lines and the same counts.</li>
        <li>A native test that runs past sixty times <C>time_budget</C> is stopped, and fails.</li>
      </ul>
      <H2>The fakes native code has</H2>
      <P>
        Native code has seven of the <Link href="/docs/errors/testing/fakes/">fakes</Link> so far. Each gives the same
        values as the interpreter&apos;s, from one shared implementation:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <C>Env</C>, for a <C>test</C> block given <C>with Env = fake</C>, and the{" "}
          <Link href="/docs/errors/testing/test-blocks/#a-test-s-environment-is-empty">empty environment</Link> of one that says nothing of it. Neither reads a real variable, so{" "}
          <C>&quot;the shop&apos;s mode is read&quot;</C> runs. A test may set its variables, as{" "}
          <C>&quot;the shop is open&quot;</C> does. One with <C>with Env = real</C> runs too, and reads the real
          environment.
        </li>
        <li>
          <C>Fs</C>, for a <C>test</C> block given <C>with Fs = fake</C>: an empty disk in memory, never full. Every
          file call goes to it, so <C>&quot;the table is saved&quot;</C> writes and reads back a file that never
          reaches the real disk.
        </li>
        <li>
          <C>Net</C>, for a <C>test</C> block given <C>with Net = fake</C>: the interpreter&apos;s fake network. A{" "}
          <C>connect</C> or <C>connect_tls</C> fails with the same <C>NetError</C>, or reaches the same fake server,
          which answers once; <C>listen</C>, <C>bind</C> and <C>connect_quic</C> fail. Nothing goes on the network,
          so <C>&quot;the rates are fetched&quot;</C> runs.
        </li>
        <li>
          <C>Clock</C>, for a <C>test</C> block given <C>with Clock = fake</C>, and for every <C>example</C>. It starts
          at 2026-01-01 00:00 UTC, and a sleep moves it on at once.
        </li>
        <li>
          <C>Window</C> and <C>Input</C>, for every <C>test</C> block: the same windows in memory, with the{" "}
          <Link href="/docs/errors/testing/windows-in-tests/">events the test scripted</Link>. Nothing is drawn on a
          screen, and dialogs cancel.
        </li>
        <li>
          <C>Random</C>, always. Each test draws from a seed made from the run&apos;s seed and its name, and each task
          it spawns from a generator of its own, so a test gives the same numbers in both engines.
        </li>
      </ul>
      <P>
        A test that would reach the real <C>Fs</C>, <C>Net</C> or clock, like{" "}
        <C>&quot;the real table&quot;</C>, isn&apos;t run. Its reason says to give it <C>with Fs = fake</C>,{" "}
        <C>with Net = fake</C> or <C>with Clock = fake</C>.
      </P>
      <H2>What native tests can&apos;t do yet</H2>
      <P>
        A native test&apos;s output is captured, but nothing else real may be reached. So a test that reaches C and
        uses any other capability but <C>Console</C> is not run: <C>needs the Audio fake, which native code doesn&apos;t
        have yet</C>. A capability the program declares is no such one: give it an implementation,{" "}
        <C>with Payments = FakePayments()</C>, and the test runs. A test that calls <C>time.freeze</C> runs too, on a
        fake clock from the freeze on.
      </P>
      <P>
        A test that reaches C and asks an AI model runs only with <C>with Ai = real</C> and{" "}
        <Link href="/docs/errors/testing/test-blocks/#asking-a-real-model"><C>--real-ai</C></Link>. Native code runs a
        test from its start, so what it asked before it reached C is asked twice.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A test not run is listed with the reason, and it doesn&apos;t fail <C>kavach test</C>.</li>
        <li>Where native code can&apos;t be built, because there is no linker or C compiler, each of these tests is listed as not run, with why.</li>
        <li>Generated cases are still not made for a function that reaches C: it is listed as <C>not generated</C>. Its examples and <C>test</C> blocks check it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/02-every-function-is-tested.md" label="spec 11.2 · tests that reach C" />
        <SrcRef file="docs/spec/11-testing/02-every-function-is-tested.md" label="spec 11.2 · the fakes native code has" />
        <SrcRef file="compiler/interp/src/testing/mod.rs" line={102} symbol="fn reached_native" label="set aside for native code" />
        <SrcRef file="tools/cli/src/native_tests.rs" line={47} symbol="fn run" label="the native runner" />
        <SrcRef file="tools/cli/src/native_tests.rs" line={26} symbol="NATIVE_FAKES" label="the fakes native code has" />
        <SrcRef file="tools/cli/src/native_tests.rs" line={269} symbol="fn no_fake" />
        <SrcRef file="runtime/core/src/fake_fs.rs" line={38} symbol="pub struct Disk" label="the Fs fake, shared" />
        <SrcRef file="runtime/core/src/fake_clock.rs" line={16} symbol="pub struct Clock" label="the Clock fake, shared" />
        <SrcRef file="runtime/core/src/fake_net.rs" line={44} symbol="pub fn open" label="the Net fake, shared" />
        <SrcRef file="runtime/native/features/src/rt_fake_net.rs" symbol="fn open" label="the Net fake in native code" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={94} symbol="tests_that_reach_c_run_in_native_code" label="tested" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={156} symbol="without_a_linker_tests_that_reach_c_are_not_run" label="no linker, tested" />
        <SrcRef file="tools/cli/tests/c_tests_env.rs" line={16} symbol="native_tests_get_the_env_fake" label="the Env fake, tested" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={330} symbol="native_tests_get_the_fs_fake" label="the Fs fake, tested" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={199} symbol="native_tests_get_the_clock_fake" label="the Clock fake, tested" />
        <SrcRef file="tools/cli/tests/c_tests.rs" line={275} symbol="native_tests_get_the_random_fake" label="the Random fake, tested" />
        <SrcRef file="tools/cli/tests/c_tests_net.rs" line={105} symbol="native_tests_get_the_net_fake" label="the Net fake, tested" />
        <SrcRef file="tools/cli/tests/c_tests_window.rs" line={85} symbol="native_tests_get_the_window_fakes" label="the Window fake and time.freeze, tested" />
      </div>
    </>
  ),
};
