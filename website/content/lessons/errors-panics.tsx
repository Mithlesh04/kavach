import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { conformanceRun } from "@/lib/conformance";
import { loadProject } from "@/lib/samples";
import { specBlockWith, specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, Syntax } from "./parts";
import { Table } from "./spec-table";

// How a program ends, as spec 5.8 lists it.
const stops = specTables("05-errors.md", "5.8")[0];

const panicInTask = loadProject("tasks/panic-in-task", ["src/main.kav"]);
const panicCalls = loadProject("errors/panic-calls", ["src/main.kav"]);
const trace = loadProject("errors/trace", ["src/main.kav"]);
const LIBRARY_PANIC = "tests/conformance/05-errors/a-panic-in-the-library-points-at-the-call.kav";
const LIBRARY_REQUIRE = "tests/conformance/05-errors/a-library-require-points-at-the-call.kav";
const libraryPanic = conformanceRun(LIBRARY_PANIC);
const libraryRequire = conformanceRun(LIBRARY_REQUIRE);

// ---------- Panics ----------

export const panicsDoc: LessonDoc = {
  lead: "A panic stops the program at once, or only its task in a task. It is for bugs, not for failures you expect.",
  simple: <>A panic is like the emergency stop button on a machine: it halts the work at once. It is meant for mistakes in the program itself, not for everyday problems like a missing file.</>,
  minutes: 4,
  before: ["errors/errors"],
  body: (
    <>
      <Ex name="errors/share.panics" />
      <P>A panic happens on:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>an index past the end of a list, and a division by zero;</li>
        <li>a whole number too big for its type (checked in every build);</li>
        <li>a broken <Link href="/docs/errors/contracts/">contract</Link>, and calls nested too deeply;</li>
        <li>running out of memory: <C>panic: out of memory (asked for N bytes)</C>, with no file and line, because nothing more may be asked of memory;</li>
        <li>asking for more than Kavach makes in one go (1 GB), as <C>&quot;ab&quot;.repeat(n)</C> with a huge <C>n</C> does. These calls fail with a <C>MemoryError</C> instead when the program handles it: see <Link href="/docs/errors/running-out-of-memory/">Running out of memory</Link>;</li>
        <li>an explicit <C>panic(&quot;…&quot;)</C>.</li>
      </ul>
      <Note>
        Expected failures, such as bad input or a missing file, are errors (<C>!</C>), not panics. A panic means the
        program itself is wrong.
      </Note>
      <H2>Where a panic points</H2>
      <P>
        A panic shows <C>at</C> the line where it happened. When that line is inside the standard library, it shows
        the line of your code that called into the library instead: the call that passed the wrong value, which is the
        line you can change. Here the shapes don&apos;t fit, and the panic points at <C>a @ b</C> in{" "}
        <C>product</C>, not at a line of <C>std.tensor</C>. The library&apos;s own line comes under it, as{" "}
        <C>inside &lt;file&gt;:&lt;line&gt;</C>, for whoever looks into the library:
      </P>
      <CodeBlock code={libraryPanic.code} file="main.kav" output={libraryPanic.output} outcome="panic" />
      <P>A library function&apos;s <C>require</C> points at your call the same way, as the caller has the bug:</P>
      <CodeBlock code={libraryRequire.code} file="main.kav" output={libraryRequire.output} outcome="panic" />
      <P>
        A <Link href="/docs/standard-library/desktop-apps/#crash-reports">crash report</Link> still lists the library&apos;s
        functions that were running.
      </P>
      <H2>The calls that led to it</H2>
      <P>
        Under its place, a panic also prints each call of your code that led to it, the innermost first. Here line 2
        panicked, called from line 6, called from line 10. A program in machine code lists the same calls, as the
        second run shows:
      </P>
      <CodeBlock code={panicCalls.files[0].code} file="src/main.kav" />
      <Terminal session={panicCalls.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Only places are printed, never the values given to a call, as one may be a secret.</li>
        <li>Calls in a row on one line show it once. Of more than 20 calls, as in a deep recursion, only the 10 innermost and the 10 outermost are shown.</li>
        <li>In a task, the list ends at its <C>spawn</C>; in an agent&apos;s handler, at the send.</li>
        <li>The calls are gathered only once there is a panic, so a program that doesn&apos;t panic runs as fast. A built program holds a table of where each call is, 8 bytes a call.</li>
        <li>Only the panic&apos;s own place is printed by a library made with <C>kavach build --lib</C>, by a program for a board, and by code that <C>kavach run --hot --native</C> swapped in.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" line={256} symbol="The calls that led to a panic" label="spec 5.6 · the calls" />
        <SrcRef file="compiler/interp/src/panic_places.rs" line={120} symbol="fn panic_lines" label="what is printed" />
        <SrcRef file="docs/decisions/0293-calls-that-led-to-a-panic.md" label="decision 0293" />
        <SrcRef file="tests/conformance/05-errors/a-panic-lists-the-calls-that-led-to-it.kav" label="tested" />
        <SrcRef file="tests/conformance/05-errors/a-panic-lists-calls-the-compiler-joined.kav" label="small functions, tested" />
        <SrcRef file="tests/conformance/05-errors/a-deep-recursions-panic-leaves-out-the-middle.kav" label="a deep recursion, tested" />
      </div>
      <H2>A panic in a task</H2>
      <P>
        A panic in a <Link href="/docs/concurrency/tasks/">task</Link> stops only that task, as in Tokio and Java.
        The rest of the program goes on:
      </P>
      <CodeBlock code={panicInTask.files[0].code} file="src/main.kav" />
      <Terminal session={panicInTask.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The panic is printed to standard error when it happens, with its place. It is shown after the program&apos;s
          output here, but it came before <C>panicked: …</C>.
        </li>
        <li>
          <C>.wait()</C> on that task fails with an error whose message is{" "}
          <C>panicked: &lt;message&gt; at &lt;file&gt;:&lt;line&gt;</C>.
        </li>
        <li>The program ends as usual, with code <C>0</C>.</li>
        <li>A panic in the main task still ends the program, with code <C>101</C>.</li>
        <li>
          A panic in an agent&apos;s handler stops just that handler, and the send fails the same way: see{" "}
          <Link href="/docs/agents/running-an-agent/">Running an Agent</Link>.
        </li>
      </ul>
      <P>
        Running a part in a task on purpose, to keep its bug from stopping the rest, and what a panic lets go of:{" "}
        <Link href="/docs/errors/panics/containing-a-panic/">Containing a panic</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0065-a-panic-stops-only-its-task.md" label="decision 0065 · a panic stops only its task" />
        <SrcRef file="tests/conformance/09-concurrency/a-panic-stops-only-its-task.kav" label="a panic in a task, tested" />
        <SrcRef file={LIBRARY_PANIC} label="where a library panic points, tested" />
        <SrcRef file={LIBRARY_REQUIRE} label="a library require, tested" />
        <SrcRef file="tests/conformance/05-errors/a-panic-in-the-library-shows-the-librarys-line.kav" label="the library's line, tested" />
      </div>
    </>
  ),
};

export const panicsWhatDoc: LessonDoc = {
  lead: "Write panic(\"message\") for a state that must never happen. For overflow you expect, use checked_add.",
  simple: <>Use <C>panic</C> as an alarm for something that should be impossible. When a number might simply grow too big, <C>checked_add</C> lets you handle that calmly instead.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="errors/explicit.panics" />
      <P>
        <C>panic(&quot;…&quot;)</C> may stand anywhere a value may, too: in a <C>match</C> arm or a branch of an{" "}
        <C>if</C>. It gives no value, as it never returns, so the other arms decide the type:
      </P>
      <Ex name="errors/panic-as-value.panics" />
      <P>So a <C>catch</C> handler may hold it too, for an error that means a bug:</P>
      <Ex name="errors/panic-in-catch.panics" />
      <SrcRef file="docs/spec/05-errors.md" line={174} label="spec 5.6 · panic gives no value" />
      <H2>When overflow is possible</H2>
      <P>
        <C>checked_add</C> gives <C>none</C> instead of panicking, and <C>wrapping_add</C> wraps around on purpose,
        where that is what you mean:
      </P>
      <Ex name="errors/checked" />
      <P>
        There are also <C>checked_sub</C>, <C>checked_mul</C> and <C>checked_div</C>. Ask the result at once, with{" "}
        <C>??</C> or <C>if let</C>, and a built program makes no optional in between, so a check in a hot loop costs
        little more than plain arithmetic:
      </P>
      <Ex name="errors/checked-each-round" />
      <P>
        <C>checked_div</C> gives <C>none</C> for a division by zero too, as well as for the one division that
        overflows, the smallest <C>Int</C> divided by -1:
      </P>
      <Ex name="errors/checked-div" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" label="spec 5.6 · overflow" />
        <SrcRef file="tests/conformance/05-errors/checked-results-are-asked-each-round.kav" label="asked each round, tested" />
        <SrcRef file="tests/conformance/05-errors/checked-division-is-asked-each-round.kav" label="checked_div, tested" />
        <SrcRef file="compiler/passes/src/checked_fits.rs" label="the pass that drops the optional" />
      </div>
    </>
  ),
};

export const stopsDoc: LessonDoc = {
  lead: "How a program ends tells the shell what happened: 0 for success, 1 for an error from main, 101 for a panic in main.",
  simple: <>When a program ends, it leaves a short note for whoever started it, like a receipt: one number that says whether it finished well, failed with an error, or panicked.</>,
  minutes: 2,
  body: (
    <>
      <Table header={stops.header} rows={[["It finished", "nothing", "`0`"], ...stops.rows]} wrapFirst />
      <P>
        These messages never go to standard output, so a program&apos;s real output stays clean when it is piped
        into another program.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          Ctrl+C, a closed terminal and <C>SIGTERM</C> end the program the way <C>cli.exit</C> does: what it printed
          is flushed, and logs and traces are sent before it ends. A second Ctrl+C ends it at once.
        </li>
        <li>This holds for <C>kavach run</C> and for programs built with <C>kavach build</C>.</li>
        <li>
          These exits run no <Link href="/docs/memory/automatic-memory/freed-immediately/#cleanup-of-your-own-drop">drop</Link>: a value&apos;s cleanup is skipped, so a{" "}
          <C>TempFile</C> stays on the disk. Work that must be cleaned up on a stop takes a hold (below) and cleans up
          itself.
        </li>
      </ul>
      <P><C>cli.exit</C> shows it: the lock is never released.</P>
      <Ex name="errors/exit-skips-drop" />
      <SrcRef file="docs/decisions/0062-crashes-restarts-and-clocks.md" label="decision 0062 · crashes and clocks" />
      <H2>The path an error took</H2>
      <P>
        When <C>main</C> ends with an error, <C>kavach run</C> and <C>kavach run --native</C> also print each{" "}
        <C>try</C> the error passed through, the innermost first. The error here began at line 2, then passed
        lines 6 and 12:
      </P>
      <CodeBlock code={trace.files[0].code} file="src/main.kav" />
      <Terminal session={trace.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A <C>context</C> keeps the path, as the error inside is the same one.</li>
        <li>A <C>catch</C> that handles the error ends its path. If the handler fails, a new path starts.</li>
        <li>A program from <C>kavach build</C> prints only the message.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" line={377} symbol="error trace" label="spec 5.8 · the error trace" />
        <SrcRef file="tests/conformance/05-errors/an-error-trace-keeps-its-context.kav" label="context, tested" />
        <SrcRef file="tests/conformance/05-errors/a-catch-ends-an-error-trace.kav" label="catch, tested" />
      </div>
      <H2>Finishing before a stop</H2>
      <P>
        A program with work it must not cut off (requests being answered, a file half written, a queue to empty)
        takes a hold with <C>cli.on_stop(grace)</C>. While a hold is kept, the first stop signal doesn&apos;t end
        the program: <C>hold.asked()</C> turns <C>true</C>, and the program finishes what it is doing.
      </P>
      <Syntax code={specBlockWith("05-errors.md", "5.8", "cli.on_stop(grace: 30.seconds)")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The program ends, with the signal&apos;s exit code, once every hold is let go of with <C>hold.done()</C>, when the longest <C>grace</C> has passed, or when <C>main</C> returns.</li>
        <li>A second signal ends it at once.</li>
        <li>A hold needs no capability. <C>http.serve</C> takes one of its own, so a server finishes the requests under way before the program ends.</li>
      </ul>
      <P>Without a stop signal, <C>hold.asked()</C> stays <C>false</C>:</P>
      <Ex name="errors/on-stop" />
      <H2>Signals that warn a job</H2>
      <P>
        A batch scheduler can warn a job before it ends it: Slurm&apos;s <C>--signal=USR1@120</C> sends{" "}
        <C>SIGUSR1</C> two minutes before the time limit. A hold names such signals with <C>also</C>:{" "}
        <C>StopSignal.Usr1</C> for <C>SIGUSR1</C>, <C>StopSignal.Usr2</C> for <C>SIGUSR2</C>. Both come from{" "}
        <C>use std.cli</C> (<SrcRef file="stdlib/cli/cli.kav" line={32} symbol="pub type StopSignal" />).
      </P>
      <Ex name="errors/on-stop-usr1" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          Once a hold has named a signal, that signal stops the program as <C>SIGTERM</C> does, for the rest of the
          run: <C>hold.asked()</C> turns <C>true</C>, and every hold gets its grace.
        </li>
        <li>The program then ends with code 128 plus the signal&apos;s number: 138 for <C>SIGUSR1</C> on Linux, 158 on macOS.</li>
        <li>A signal no hold has named keeps the system&apos;s default: it ends the program at once.</li>
        <li>
          Windows has no <C>SIGUSR1</C> or <C>SIGUSR2</C>, so naming them does nothing there. The same program runs on
          a laptop and on a cluster. The run above got no signal, so it ran its three steps.
        </li>
        <li>A spot instance, a preempted cloud machine or a Kubernetes pod being taken away gets <C>SIGTERM</C>, so it needs no name.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/05-errors.md" label="spec 5.8 · how a program ends" />
        <SrcRef file="tests/conformance/14-standard-library/cli-on-stop-needs-no-capability.kav" label="tested" />
        <SrcRef file="tools/cli/tests/stopping.rs" label="signals tested (Unix)" />
        <SrcRef file="docs/decisions/0088-finishing-before-a-stop.md" label="decision 0088" />
      </div>
    </>
  ),
};
