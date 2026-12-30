import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProjectFiles } from "@/lib/samples";
import { fileFigure } from "@/lib/spec-tables";
import { Ex, Files, H2, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Testing › test blocks ----------
//
// Spec 11.8: a test block, its asserts, close floats (14.7), the capabilities it is given,
// the tasks it leaves, ending it early with return, and where its file
// goes.

const beside = loadProjectFiles("testing/beside");

// The message a stopped test gets, read from the CLI: the test's name and the seconds filled in.
const stuck = fileFigure("tools/cli/src/main.rs", /"(error: \{name\} has run for [^"]*)"/)
  .replace("{name}", 'test "…"')
  .replace("{}", "N")
  .replace("{}", "M");

/** What a test block's `env(name)` reads (spec 11.8). */
const TEST_ENV: [write: string, finds: string][] = [
  ["uses Env", "only the variables kavach test --env gives"],
  ['uses Env with Env = fake(vars: {"SHOP_PORT": "3000"})', "the variables the test sets, then those --env gives"],
  ["uses Env with Env = fake", "made-up ones: each name is either not set, or set to generated text"],
  ["uses Env with Env = real", "the real environment, as a running program does"],
];

export const testBlocksDoc: LessonDoc = {
  lead: "A test block checks a story of several steps that contracts can't express.",
  simple: <>Some checks are a little story: first do this, then that, then look at the result. A <C>test</C> block writes down such a story, for what contracts alone can&apos;t describe.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="testing/sub-story.test" />
      <P>
        <C>assert</C> checks a condition. The report also flags <C>total_paid</C> as weakly tested: it has a story
        but no contract, so only some of its behaviour is checked.
      </P>
      <P>
        When an <C>assert</C> on <C>==</C>, <C>!=</C>, <C>&lt;</C>, <C>&gt;</C>, <C>&lt;=</C> or <C>&gt;=</C> fails,
        it shows both sides, each worked out once, so you see what the code gave without adding a <C>print</C>.
        A side made from a <Link href="/docs/agents/secrets/errors-and-panics/">secret</Link> shows as{" "}
        <C>&lt;secret&gt;</C>:
      </P>
      <Ex name="testing/assert-sides.test" />
      <P>
        Under it is the line that failed, <C>at assert-sides.kav:7</C>, then each call of your program that led there,
        innermost first, as for a panic.
      </P>
      <SrcRef file="tests/conformance/11-testing/a-failing-assert-shows-both-sides.kav" label="both sides, tested" />
      <Ex name="testing/sub-random.test" />
      <H2>Comparing floats</H2>
      <P>
        Rounding makes most computed floats differ in their last bits, so a test compares them as close, never
        with <C>==</C>. <C>test.assert_close(got, want)</C> from <C>std.test</C> fails with a <C>NotClose</C> that
        names both values and their difference, and <C>try</C> turns it into the test&apos;s failure.{" "}
        <C>test.assert_all_close</C> compares two lists of floats:
      </P>
      <Ex name="testing/assert-close.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The first line passes: <C>Float32(0.1) * Float32(3.0)</C> is not exactly <C>0.3</C>, but it is close.</li>
        <li>
          Close is one rule in all of Kavach, the same as <C>x.near(y)</C>: equal, or within a share of the larger
          (<C>rel</C>), or within a small gap near zero (<C>abs</C>). <C>ulps</C> counts steps from one float to the next,
          and is off unless given.
        </li>
        <li><C>NaN</C> is close to nothing, not even to <C>NaN</C>. An infinity is close only to itself.</li>
        <li>
          It fails with an error, not a panic, so code outside tests can handle it too:{" "}
          <C>test.assert_close(a, b) catch e =&gt; print(e.why)</C>. <C>tensor.assert_close</C> does the same for
          tensors.
        </li>
      </ul>
      <ModuleTable file="07-test.md" number="14.7" first="Tolerance" />
      <P>Giving one tolerance leaves the others at their defaults: <C>test.is_close(100.0, 101.0, rel: 0.01)</C> is <C>true</C>.</P>
      <P>
        A tolerance below 0 breaks the functions&apos; contract: a panic. Written out, <C>ulps: -1</C>,{" "}
        <C>rel: -0.1</C> or <C>abs: -0.1</C> is a compile error.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/07-test.md" line={28} label="spec 14.7 · close floats" />
        <SrcRef file="stdlib/test/test.kav" line={71} symbol="pub fn is_close" />
        <SrcRef file="stdlib/test/test.kav" line={84} symbol="pub fn assert_close" />
        <SrcRef file="stdlib/test/test.kav" line={94} symbol="pub fn assert_all_close" />
        <SrcRef file="stdlib/tensor/tensor.kav" line={445} symbol="pub fn assert_close" label="tensor.assert_close" />
        <SrcRef file="tests/conformance/14-standard-library/assert-close-fails-a-test.kav" label="a test fails, tested" />
        <SrcRef file="tests/conformance/14-standard-library/close-floats-default-to-near.kav" label="near's defaults, tested" />
        <SrcRef file="tests/conformance/14-standard-library/close-floats-take-rel-and-abs.kav" label="rel and abs, tested" />
        <SrcRef file="tests/conformance/14-standard-library/close-floats-nan-is-close-to-nothing.kav" label="NaN, tested" />
      </div>
      <H2>Tests use nothing unless given</H2>
      <P>
        A test runs with no capabilities unless its name is followed by <C>uses</C>. Reaching one without it,
        directly or through a function, is a compile error:
      </P>
      <Ex name="testing/test-uses.fails" />
      <P>
        Say what the test needs with <C>uses</C>. A test given <C>Fs</C>, <C>Net</C> or <C>Clock</C> reaches
        the real one. Add <C>with Fs = fake</C> to get an empty file system in memory instead, never full,
        so nothing the test writes reaches the disk:
      </P>
      <Ex name="testing/test-uses.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The console, the clock and random numbers are always there: a test run captures the output, can freeze the clock and seeds the numbers.</li>
        <li>A test can also hand in its own implementation of a capability the program declares: <C>{"test \"refund flow\" with Payments = FakePayments() { … }"}</C>. It answers the calls of the test and of the tasks it spawns.</li>
      </ul>
      <P>
        <C>with Net = fake</C> and <C>with Clock = fake</C> give the other fakes the same way.
      </P>
      <H2>Faking one method</H2>
      <P>
        One method needs no type of its own: give it a lambda, <C>with Payments.refund = (order, amount) =&gt; …</C>.
        Its parameters take the method&apos;s types. An agent the test starts gets the test&apos;s fakes, so{" "}
        <C>Refunder.start()</C> is enough:
      </P>
      <Ex name="testing/fake-method.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A call of a method the test doesn&apos;t fake panics, and says how to give it one, as the second test shows.</li>
        <li>Several methods are faked with commas: <C>with Payments.refund = …, Payments.charge = …</C>.</li>
        <li>An implementation given to <C>start</C> wins over the test&apos;s.</li>
        <li>A fake that counts its calls or keeps state is a type, as above.</li>
        <li>When two modules each declare a <C>Payments</C>, name it through its module: <C>with pay.Payments.refund = …</C>.</li>
      </ul>
      <SrcRef file="docs/decisions/0317-a-tests-fake-of-one-method.md" label="decision 0317 · a fake of one method" />
      <H2>A test&apos;s environment is empty</H2>
      <P>
        A test given <C>Env</C> sees none of the machine&apos;s{" "}
        <Link href="/docs/tools/environment-variables/">environment variables</Link>. So a key on your machine never
        reaches a test by chance, and the test gives the same result everywhere. Reading a variable that isn&apos;t
        there fails, and the error says how to set it:
      </P>
      <Ex name="testing/env-empty.test" />
      <P>A test sets its own with <C>{"with Env = fake(vars: {…})"}</C>, for this test only:</P>
      <Ex name="testing/env-vars.test" />
      <P>The four ways to choose what a test sees:</P>
      <div className="overflow-x-auto">
        <table className="w-full min-w-[460px] border-collapse text-left text-sm">
          <thead>
            <tr className="border-b border-line text-muted">
              <th className="py-2 pr-4 font-medium">After the test&apos;s name</th>
              <th className="py-2 font-medium">What <C>env(name)</C> finds</th>
            </tr>
          </thead>
          <tbody>
            {TEST_ENV.map(([write, finds]) => (
              <tr key={write} className="border-b border-line align-top">
                <td className="py-2 pr-4"><C>{write}</C></td>
                <td className="py-2">{finds}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A variable the test sets wins over <C>kavach test --env</C>, which still gives those the test doesn&apos;t name.</li>
        <li>A <C>.env</C> file and <C>[env.vars]</C> aren&apos;t read for an empty environment.</li>
        <li>The values are <Link href="/docs/agents/secrets/">secrets</Link> when <C>env</C> reads them, as real ones are. Use made-up ones.</li>
        <li>A name no variable can have, such as <C>MY PORT</C>, is a panic.</li>
        <li>The tasks the test spawns see the same variables.</li>
      </ul>
      <P>A test that must read the real environment asks for it, with no flag needed:</P>
      <Ex name="testing/env-real.test" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · a test's environment" />
        <SrcRef file="tests/conformance/11-testing/a-tests-environment-is-empty.kav" label="empty, tested" />
        <SrcRef file="tests/conformance/11-testing/a-test-may-set-its-own-variables.kav" label="its own variables, tested" />
        <SrcRef file="tests/conformance/11-testing/a-test-may-ask-for-the-real-environment.kav" label="the real one, tested" />
      </div>
      <H2>Devices are always fake</H2>
      <P>
        A test never reaches the machine&apos;s devices. A test given <C>Clipboard</C>, <C>Window</C>, <C>Input</C>,{" "}
        <C>Serial</C>, <C>Audio</C>, <C>Microphone</C> or <C>Keychain</C> always gets its fake, with no{" "}
        <C>with</C> needed. So a test can&apos;t change what a person copied, open a window or make a sound:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The clipboard is a fake in memory, empty at the start: see <Link href="/docs/standard-library/clipboard/#in-tests">Clipboard</Link>.</li>
        <li>Windows are in memory and get no events: <C>events()</C> gives <C>[]</C>. Dialogs cancel, <C>app.keep_awake</C> does nothing and <C>app.notify</C> shows nothing. The only gamepads are those its scripted events connect.</li>
        <li>No serial port is connected: <C>devices.serial_ports()</C> gives <C>[]</C>, and <C>open_serial</C> fails with <C>NotFound</C>.</li>
        <li>There is no sound device: <C>play</C>, <C>voice</C>, <C>stream</C>, <C>listen</C> and <C>record</C> fail with <C>AudioError.Unavailable</C>. Sounds are still made and read as usual.</li>
        <li>The system&apos;s secret store is in memory, and empty at the start.</li>
        <li>Writing <C>with Window = fake</C> or <C>with Input = fake</C> changes nothing, but <C>fake(events: [...])</C> and <C>fake(frames: [...])</C> still choose a window&apos;s events: see <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.</li>
      </ul>
      <P>
        Real devices are tried only by running a program. <C>ask</C> is the other way round: in a <C>test</C> block
        it gets generated answers, as in a generated test, so a test never calls a model by chance. Only{" "}
        <C>Ai</C> (<Link href="#asking-a-real-model">below</Link>) and <C>Env</C> take <C>real</C>:
      </P>
      <Ex name="testing/real-disk.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · devices are fake" />
        <SrcRef file="tests/conformance/11-testing/tests-use-nothing-unless-given.kav" label="tested" />
        <SrcRef file="tests/conformance/11-testing/a-test-may-ask-for-the-fake-disk.kav" label="fake disk, tested" />
        <SrcRef file="tests/conformance/11-testing/a-test-block-gets-the-fake-clipboard.kav" label="fake clipboard, tested" />
        <SrcRef file="tests/conformance/11-testing/a-test-block-gets-the-fake-window.kav" label="fake window, tested" />
        <SrcRef file="tests/conformance/11-testing/ask-in-a-test-gets-generated-answers.kav" label="ask, tested" />
        <SrcRef file="tests/conformance/11-testing/only-ai-and-env-take-real.kav" label="only Ai and Env take real, tested" />
      </div>
      <H2>Scripted AI answers</H2>
      <P>
        A test that needs particular answers from the model scripts them with{" "}
        <C>with Ai = fake(answers: [...])</C>. Each <C>ask</C> takes the next answer, in order. The answers may be of
        different types, one for each <C>ask</C>, and an <C>AiError</C> as an answer makes that <C>ask</C> fail with
        it:
      </P>
      <Ex name="testing/ai-answers.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An answer must be a valid <C>T</C> of its <C>ask</C>, checked as a model&apos;s answer is. One that isn&apos;t is a panic that names the answer and the type.</li>
        <li>An <Link href="/docs/agents/ask/usage-and-cost/"><C>ai.ask_full</C></Link> takes the next answer too, as its <C>value</C>.</li>
        <li>An <C>ask</C> in a task the test spawns takes its answer from the same list.</li>
        <li><C>Window</C>, <C>System</C>, <C>Ai</C> and <C>Env</C> are the only fakes that take arguments.</li>
      </ul>
      <P>An <C>ask</C> after the last answer is a panic, so the test fails:</P>
      <Ex name="testing/ai-answers-out.test" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · scripted answers" />
        <SrcRef file="tests/conformance/11-testing/ai-fake-gives-scripted-answers.kav" label="tested" />
        <SrcRef file="tests/conformance/11-testing/ai-fake-answers-must-fit.kav" label="must fit, tested" />
        <SrcRef file="tests/conformance/11-testing/ai-fake-answers-run-out.kav" label="running out, tested" />
      </div>
      <H2>Asking a real model</H2>
      <P>
        A test that asks the real model says <C>with Ai = real</C>. It costs money, so <C>kavach test</C> skips it and
        says how to run it. Nothing in it runs:
      </P>
      <Ex name="testing/real-ai-skipped.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>kavach test --real-ai</C> runs these tests too. <C>--test &quot;name&quot;</C> needs the flag as well.</li>
        <li>A skipped test neither passed nor failed, and the exit code ignores it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · --real-ai" />
        <SrcRef file="tests/conformance/11-testing/a-test-asking-a-real-model-is-skipped.kav" label="tested" />
      </div>
      <H2>Answering approvals</H2>
      <P>
        An agent&apos;s <Link href="/docs/agents/agents/approve/">approve</Link> asks a person. A test answers for them
        with <C>approvals: [yes, no]</C>, written last, right before the body. Each request takes the next answer:{" "}
        <C>yes</C> approves it, and <C>no</C> refuses the call with <C>Denied</C>:
      </P>
      <Ex name="testing/approvals.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The second test gave one answer too many, so it fails. It also fails when a request comes after the last answer.</li>
        <li>A call that needs two roles takes two answers.</li>
        <li>Without <C>approvals:</C> there is no one to ask, so the call is refused.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · approvals" />
        <SrcRef file="tests/conformance/11-testing/approvals-are-answered-in-order.kav" label="tested" />
        <SrcRef file="tests/conformance/11-testing/approvals-left-unused-fail-the-test.kav" label="answers left, tested" />
        <SrcRef file="tests/conformance/11-testing/approvals-that-run-out-fail-the-test.kav" label="answers run out, tested" />
      </div>
      <H2>A test ends with its tasks</H2>
      <P>
        A <C>test</C> block is a function of its own for its tasks: those it spawned and left running are cancelled
        when it ends, as a function&apos;s are (<Link href="/docs/concurrency/tasks-never-leak/">Tasks Never Leak</Link>). Here the worker still waits for
        a job when the test ends; it is cancelled, and the run goes on. A server a test started doesn&apos;t keep the
        run going either.
      </P>
      <Ex name="testing/left-task.test" />
      <P>
        A test or an <C>example</C> that runs past sixty times <C>time_budget</C> (a minute by default) is stopped.{" "}
        <C>kavach test</C> names it and fails, so one waiting for something that never comes can&apos;t hang the run:
      </P>
      <CodeBlock code={stuck} file="kavach test" lang="text" />
      <P>
        A generated case stopped there, as on a slow machine, is{" "}
        <Link href="/docs/errors/testing/tests-from-types/#too-slow-for-the-budget">too slow for the budget</Link>, not
        a failure, and the run goes on.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/11-testing/a-test-cancels-the-tasks-it-leaves.kav" label="tested" />
        <SrcRef file="tools/cli/tests/project.rs" symbol="a_stuck_test_is_named_and_stopped" label="time limit, tested" />
      </div>
      <H2>Ending a test early</H2>
      <P>
        <C>return</C> ends a test, and the test has passed: every <C>assert</C> before it held. Use it for a test that
        can&apos;t go on on this machine, such as one that needs a printer or a GPU:
      </P>
      <Ex name="testing/sub-early.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The <C>assert</C> after the <C>return</C> never runs, so it can&apos;t fail the test.</li>
        <li>A <C>fail</C>, a failing <C>try</C> or a panic still fails it. Only <C>return</C> passes early.</li>
        <li>Go&apos;s tests work the same way.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · test blocks" />
        <SrcRef file="compiler/interp/src/run.rs" line={311} symbol="Flow::Return" label="return passes" />
        <SrcRef file="tests/conformance/11-testing/a-test-that-returns-has-passed.kav" label="tested" />
      </div>
      <H2>Where test blocks go</H2>
      <P>
        Beside the code they test: the tests of <C>orders.kav</C> go in <C>orders.test.kav</C>, in the same folder.
        A glance at a folder shows which modules have hand-written tests.
      </P>
      <Files name="testing/beside" first={["src/orders.kav", "src/orders.test.kav"]} terminal={false} />
      <Terminal session={beside.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>orders.test.kav</C> is part of the module <C>orders</C>: it uses the private <C>fee</C>, with no <C>use</C>.</li>
        <li><C>kavach run</C> leaves the tests out; <C>kavach test</C> runs them with the examples and the generated tests.</li>
        <li>A story across many modules goes in the project&apos;s <C>tests/</C> folder instead. It names the modules as they name each other: <C>{"use orders.{Order, total_paid}"}</C>. A test block may also sit in the file it tests.</li>
        <li>A test&apos;s name is text in quotes or backticks, shown as it is written: a <C>{"{…}"}</C> in it is not filled in.</li>
        <li>A test file must be named after a module beside it. Otherwise it is an error that says so:</li>
      </ul>
      <Files name="testing/orphan.fails" first={["src/invoice.test.kav"]} outcome="refused" />
    </>
  ),
};
