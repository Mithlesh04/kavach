import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject, loadSample } from "@/lib/samples";
import { fileFigure, fileTables, specBlock, specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, Syntax } from "./parts";
import { Table } from "./spec-table";

const ALL_CORES = "docs/architecture/tasks-on-all-cores.md";

// The look as it runs today, side by side with no look and C++, from the runs in the architecture doc.
function socketLook() {
  const table = fileTables(ALL_CORES).find((t) => t.header[0] === "Case");
  if (!table) throw new Error(`${ALL_CORES}: no table of the look that gives up`);
  return table;
}
const slowServerCpu = () => ({
  without: fileFigure(ALL_CORES, /one client 200 µs apart ([\d.–]+ s) without a look/),
  with: fileFigure(ALL_CORES, /without a look, ([\d.–]+ s) with it/),
});
const idleCoresCpu = () => fileFigure(ALL_CORES, /mostly idle `spawn cores` program does pay: (\d+% → \d+%) of a core/);

// ---------- Taking Turns ----------

const turns = loadSample("tasks/sub-turns");

export const turnsDoc: LessonDoc = {
  lead: "Tasks take turns in an order the language defines, so a program with tasks prints the same thing on every run.",
  simple: <>Tasks take turns by fixed rules, like players in a board game. Because the order never changes, the program prints the same thing every time, so a bug you see once you can see again, and fix.</>,
  minutes: 4,
  before: ["concurrency/tasks"],
  body: (
    <>
      <CodeBlock code={turns.code} file="turns.kav" output={turns.output} />
      <P>
        <C>report</C> waits with <C>time.sleep_ms</C>, which needs <C>Clock</C>, and writes no <C>uses</C>. It
        doesn&apos;t need to: a function that isn&apos;t <C>pub</C> gets its capabilities worked out by the compiler (
        <Link href="/docs/agents/capabilities/uses/">uses</Link>).
      </P>
      <P>Step through it, with what the machine does between the turns:</P>
      <Explainer id="turns" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/core/src/tasks/wait.rs" line={33} symbol="pub fn sleep_until" />
        <SrcRef file="runtime/core/src/tasks/pick.rs" line={35} symbol="fn pick" />
        <SrcRef file="runtime/native/src/rt_waits.rs" line={19} symbol="pub fn sleep_until" label="no task: a plain sleep" />
      </div>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>spawn</C> makes the new task ready; the task that spawned it keeps running.</li>
        <li>A task runs until it waits: for another task, for time, a channel, a socket, a file, or a screen&apos;s next frame. Then the task that became ready first runs.</li>
        <li>When no task is ready, the program waits for the earliest of them.</li>
        <li>
          A sleep counts from when its task became ready, not from when the machine got round to running it. A task
          that waited for its turn has that wait taken off its next sleep, so a busy machine can&apos;t change the order.
          Of two tasks that do the same work and sleep as long, the one that was ready first wakes first. For that, a
          sleep may end up to 1 ms late, never early.
        </li>
      </ul>
      <P>
        A machine that stalls can&apos;t be written in Kavach, so this rule is tested in the runtime&apos;s own Rust
        tests, where a turn can be made to start late:
      </P>
      <SrcRef file="runtime/core/src/tasks/tests.rs" symbol="a_late_turn_does_not_reorder_sleepers" label="a late turn, tested" />
      <P>
        The same holds for a sleep that is already over when its task first runs. The task became ready when the sleep
        ended, so it runs before tasks that became ready later, even ones spawned before it. Tasks that became ready at
        the same moment run in the order they were made ready. Here <C>main</C> keeps its turn for 400 ms, so both
        sleeps are over before either task starts, and the shorter one still comes first:
      </P>
      <Ex name="tasks/sleep-already-over" />
      <SrcRef file="tests/conformance/09-concurrency/a-sleep-over-before-its-first-turn-keeps-time-order.kav" label="time order, tested" />
      <P>
        Waiting for a <Link href="/docs/standard-library/gpu-screens/">GPU screen&apos;s</Link> next frame,{" "}
        <C>screen.frame()</C>, is a wait too. So a task spawned to load data takes its turn while the frame loop waits
        for the screen.{" "}
        <SrcRef file="docs/spec/09-concurrency/07-taking-turns.md" line={6} label="spec 9.7 · a frame is a wait" />{" "}
        <SrcRef file="tests/conformance/09-concurrency/screen-frame-is-a-wait.kav" label="tested" />
      </P>
      <Note>
        Why it matters: a bug in a program with threads often shows up once in a hundred runs. With fixed turns, the
        same program does the same thing every time, so a bug that happens once happens every time, and can be found.
      </Note>
      <H2>A put with room is no wait</H2>
      <P>
        A <C>put</C> into a channel that has room doesn&apos;t wait, so the task keeps its turn. Here a stage of a
        pipeline prints after its <C>put</C> before the taker prints, until a <C>put</C> finds no room and waits:
      </P>
      <Ex name="tasks/stage-turn" />
      <P>
        This holds on every core. Native code may let a <C>spawn thread</C> task compute ahead on another core, but
        only before its first effect, such as printing or putting. An LLVM build always does; Cranelift&apos;s code
        does in a program with <C>spawn cores</C>. From then on the task computes only while it holds its turn,
        like any task.{" "}
        <SrcRef file="docs/spec/09-concurrency/07-taking-turns.md" line={54} label="spec 9.7 · computing ahead" />{" "}
        <SrcRef file="tests/conformance/09-concurrency/a-stage-keeps-its-turn-after-a-put.kav" label="tested" />
      </P>
      <H2>File calls are waits too</H2>
      <P>
        Most calls of <C>std.fs</C> are waits: reading or writing a whole file, listing a folder, a file&apos;s
        details, moves and copies, <C>fs.open</C> with its <C>read_at</C> and <C>size</C>, and a writer&apos;s{" "}
        <C>create_writer</C> and <C>finish</C>. The call runs on a small pool of threads, and the other tasks take
        their turns while it works, so a slow disk holds up only the task that uses it. The tasks that are ready
        when the call starts go first, however quick the call, so the order doesn&apos;t hang on the disk&apos;s
        speed:
      </P>
      <Ex name="tasks/file-wait" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each call goes to another thread and back, some microseconds, once the program has spawned a task. A program without tasks makes the call on its own thread.</li>
        <li>A cancel or a time limit doesn&apos;t end the wait: the call finishes, and the cancel counts at the task&apos;s next wait.</li>
        <li>Inside <C>Shared.update</C>, where a task never waits, the call runs at once and keeps the turn.</li>
        <li>A <Link href="/docs/standard-library/desktop-apps/#dialogs">dialog</Link> is a wait too: other tasks run until the person answers.</li>
        <li>
          Some file calls keep the turn while they work: streamed reads (<C>fs.lines</C>, <C>fs.chunks</C>), a
          writer&apos;s <C>write</C>, which gathers the data in memory, <C>fs.map</C>, <C>fs.watch</C>, and console
          input.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/07-taking-turns.md" line={71} label="spec 9.7 · file calls are waits" />
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" line={31} label="spec 14.3 · which calls wait" />
        <SrcRef file="runtime/core/src/tasks/blocking.rs" line={101} symbol="pub fn off_worker" label="the pool" />
        <SrcRef file="runtime/core/src/tasks/tests.rs" symbol="ready_tasks_go_before_a_quick_call_returns" label="ready tasks first, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-file-call-lets-ready-tasks-run-first.kav" label="a whole file, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-file-details-call-lets-ready-tasks-run-first.kav" label="a file's details, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/07-taking-turns.md" label="spec 9.7 · taking turns" />
        <SrcRef file="docs/decisions/0020-tasks-take-turns.md" label="decision 0020" />
      </div>
    </>
  ),
};

// ---------- How Tasks Run ----------

const tasksToml = loadProject("tasks/tasks-toml.fails", ["kavach.toml"]);
/** The kinds of spawn, as spec 9.8 lists them. */
const kinds = () => {
  const t = specTables("09-concurrency/08-how-tasks-run.md", "9.8").find((x) => x.header[0] === "Written");
  if (!t) throw new Error("spec 9.8: no Written table");
  return t;
};

export const howTasksRunDoc: LessonDoc = {
  lead: "Each spawn says how its task runs: plain spawn is a coroutine, spawn thread gets a thread of its own, spawn cores runs on any core, spawn process gets a process of its own. The turns, and the output, stay the same.",
  simple: <>You choose, task by task, how the work is shared out: one worker switching between many small jobs, a worker of its own for a job that blocks, every core for heavy work, or a separate room for risky work that might get stuck. Either way the tasks take turns in the same order, so only the speed changes, never the result.</>,
  minutes: 6,
  before: ["concurrency/taking-turns"],
  body: (
    <>
      <Syntax code={specBlock("09-concurrency/08-how-tasks-run.md", "9.8")} />
      <Table header={kinds().header} rows={kinds().rows} />
      <P>Three of them in one program: a producer on the cores, a slow task on a thread of its own, a fast coroutine:</P>
      <Ex name="tasks/spawn-kinds" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>These three take the same things, a call or a block, with or without <C>within</C>, and each gives a <C>Task&lt;T&gt;</C>.{" "}<SrcRef file="tests/conformance/09-concurrency/spawn-thread-and-cores-take-what-spawn-takes.kav" label="tested" /></li>
        <li><C>thread</C>, <C>cores</C> and <C>process</C> are words only right after <C>spawn</C>; anywhere else they are names like any other.</li>
        <li>
          Whichever you choose, tasks take turns in the same order, so the program prints the same: only its speed
          changes. A <C>spawn cores</C> task keeps a looser order: its own lines come out in order, whole, and a line
          it prints before it sends a value, spawns a task or ends comes before what the receiver prints after that.
        </li>
        <li>Native code runs <C>spawn cores</C> tasks on every core the program may use (all of them, or fewer with <C>[run] cores</C> or <C>KAVACH_CORES</C>): <C>run --native</C> and every <C>kavach build</C>, with LLVM or with Cranelift (<C>KAVACH_BACKEND=cranelift</C>, or a program LLVM doesn&apos;t build yet). The interpreter (<C>kavach run</C>) runs them on one core, in turn, and prints the same.{" "}<SrcRef file="docs/spec/09-concurrency/08-how-tasks-run.md" line={23} label="spec 9.8 · every core" /></li>
        <li>A program makes these workers only when code it can reach has a <C>spawn cores</C>. One in a function that nothing calls costs nothing, also when it is in a module you use for something else: reading a <Link href="/docs/memory/shared-state/"><C>Shared</C></Link> value stays free of the copy that tasks on several cores need.</li>
      </ul>
      <H2>A task that waits gives its core away</H2>
      <P>
        A <C>spawn cores</C> task that waits gives its worker to the other tasks there until it can go on: waiting
        for a task (<C>.wait()</C>), on a channel, for a timer or for the network. So a program may have far more
        waiting tasks than cores, such as a tree of tasks each waiting for its halves, and all of them finish:
      </P>
      <Ex name="tasks/job-tree" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>No counter type is needed: a task&apos;s <C>.wait()</C>, or a channel each job puts its result in, is the counter.</li>
        <li>A task that waits inside a C call holds its worker. That is what <C>spawn thread</C> is for.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/08-how-tasks-run.md" line={25} label="spec 9.8 · waiting gives the worker away" />
        <SrcRef file="tests/conformance/09-concurrency/a-waiting-cores-task-gives-its-worker-to-others.kav" label="tested" />
      </div>
      <H2>What the machine does</H2>
      <P>Which thread runs each kind, in a program built with <C>kavach build</C> on 4 cores:</P>
      <Explainer id="spawn-kinds" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/rt_tasks.rs" line={269} symbol="fn spawn" />
        <SrcRef file="runtime/native/src/rt_workers.rs" line={22} symbol="fn count" label="a worker per core" />
        <SrcRef file="compiler/lower/src/lower_drops.rs" line={146} symbol="fn start_workers" label="workers made ready at the top" />
      </div>
      <H2>Waiting for the network</H2>
      <P>
        On Linux, a thread with nothing to run looks at its sockets for a moment (0.1 ms) before it sleeps. A reply
        often comes in that moment, so the thread skips going to sleep and being woken. There is nothing to write in
        your code. When the looks keep finding nothing, because replies come later than a look lasts, the
        thread gives up: it sleeps at once, and only looks again now and then. Measured on Linux in WSL, in ms, as
        ranges over several rounds:
      </P>
      <Table header={socketLook().header} rows={socketLook().rows} wrapFirst />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          One client beats C++ here only because C++&apos;s thread sleeps in each <C>recv</C>. A C++ program that
          polled would gain the same.
        </li>
        <li>With 100 clients on <C>spawn cores</C>, C++ is still ahead.</li>
        <li>
          A plain <C>spawn</C> server with 100 busy clients gains nothing: its one worker never has nothing to do. C++
          wasn&apos;t run that day, so its cell is empty. Plain <C>spawn</C> stays on one core, by design, so C++ on all
          cores is far ahead there.
        </li>
        <li>
          A slow plain <C>spawn</C> server&apos;s CPU doesn&apos;t change: with one client 200 µs apart,{" "}
          {slowServerCpu().without} without a look and {slowServerCpu().with} with it.
        </li>
        <li>
          A mostly idle <C>spawn cores</C> program does pay: {idleCoresCpu()} of a core, with 100 clients waiting 5 ms
          between trips.
        </li>
        <li>
          Windows has no look. There the system wakes a sleeping thread about as soon as a look would have found the
          reply, so the look only cost CPU, and it was taken out.{" "}
          <SrcRef file="runtime/net/src/net/poller/idle.rs" line={29} symbol="const LOOK" />
        </li>
      </ul>
      <div><SrcRef file={ALL_CORES} label="how tasks run on all cores: every run measured" /></div>
      <H2>A process of its own</H2>
      <P>
        <C>spawn process f(args)</C> starts the program again, and the copy runs only that call. It is for code
        Kavach can&apos;t check, such as a C or Python library that may hang: a process can be ended at once.
      </P>
      <Ex name="tasks/spawn-process" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The arguments go in as copies, and the value or the error comes back through <C>.wait()</C>, as from any
          task. What the process prints comes out in turn, like any task&apos;s lines.
        </li>
        <li>
          <C>cancel()</C> or <C>within</C> ends the process at once. It shares nothing, so nothing is left
          half-changed. A thread is never ended this way: one stopped in the middle could leave what it shares
          half-changed.
        </li>
        <li>
          Ended at once, the process runs no <C>drop</C>: the one exception to{" "}
          <Link href="/docs/concurrency/timeouts-and-cancellation/">cleanup however a task ends</Link>. Its
          guard below is never released, while the plain task&apos;s is:
        </li>
        <li>
          A panic in the call fails its task, as in any task: <C>.wait()</C> gives{" "}
          <C>panicked: &lt;message&gt; at &lt;file&gt;:&lt;line&gt;</C>, and the program goes on.
        </li>
        <li>Starting a process takes milliseconds, so it is for long or risky work.</li>
        <li>
          The copy knows its call from <C>KAVACH_PROCESS_CALL</C>, which <C>spawn process</C> sets. It is not for
          setting by hand.
        </li>
      </ul>
      <Ex name="tasks/cancel-process" />
      <P>It takes a call of a function, not a block:</P>
      <Ex name="tasks/spawn-process-block.fails" />
      <P>
        The arguments and the result go between the processes as JSON, so each must be read back from it on the
        other side. A <C>Shared</C> value, a channel, a task, a function or an agent can&apos;t be, and the compiler
        says which one:
      </P>
      <Ex name="tasks/spawn-process-shared.fails" />
      <Note>
        Refused for now: a generic function. <C>Bytes</C> go in and out as base64 text. In the interpreter, <C>spawn process</C> works under <C>kavach run</C>; a tool that runs the interpreter
        inside itself stops with a panic that says to use <C>kavach run</C>.
      </Note>
      <P>How tasks run is chosen in the code, not in <C>kavach.toml</C>. The old <C>tasks =</C> setting says where it went:</P>
      <CodeBlock code={tasksToml.files[0].code} file="kavach.toml" lang="toml" output={tasksToml.output} outcome="refused" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/08-how-tasks-run.md" label="spec 9.8 · how tasks run" />
        <SrcRef file="docs/decisions/0069-each-task-chooses-how-it-runs.md" label="decision 0069" />
        <SrcRef file="docs/decisions/0048-tasks-as-coroutines-per-core.md" label="decision 0048" />
        <SrcRef file="docs/decisions/0075-cancelling-tasks.md" label="decision 0075 · spawn process" />
        <SrcRef file="tests/conformance/09-concurrency/spawn-process-runs-a-call-in-its-own-process.kav" label="spawn process, tested" />
      </div>
    </>
  ),
};

// ---------- Thread Priority ----------

export const priorityDoc: LessonDoc = {
  lead: "tasks.set_priority(p) asks the system to run the calling thread ahead of others, behind them, or as usual. It is a request: where the system refuses, nothing changes.",
  simple: <>Some work must never be late, like a game&apos;s sound. You can ask the machine to serve that worker first. The machine may say no, and then everything goes on as before.</>,
  minutes: 3,
  before: ["concurrency/how-tasks-run"],
  body: (
    <>
      <Syntax code={"tasks.set_priority(Priority.High)    // Low | Normal | High"} />
      <Ex name="tasks/priority" />
      <Table
        header={["Name", "What it asks", "Windows", "Linux (nice value)"]}
        rows={[
          ["`Priority.Low`", "Run this thread behind others", "`THREAD_PRIORITY_LOWEST`", "10"],
          ["`Priority.Normal`", "As usual: every thread starts here", "`THREAD_PRIORITY_NORMAL`", "0"],
          ["`Priority.High`", "Run this thread ahead of others", "`THREAD_PRIORITY_HIGHEST`", "-10"],
        ]}
      />
      <P>On other systems it does nothing yet. Either way the program prints the same: priority changes only how fast it runs.</P>
      <H2>Only on a thread of its own</H2>
      <P>
        It sets the priority of a <strong>thread</strong>, so it is called only in <C>main</C> or in a{" "}
        <C>spawn thread</C> block. Anywhere else it is a compile error: a function could be called from any task,
        and a plain <C>spawn</C> or <C>spawn cores</C> block, or a function value, runs on a thread other tasks share.
      </P>
      <Ex name="tasks/priority-in-a-fn.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Plain <C>spawn</C> tasks of <C>main</C> run on <C>main</C>&apos;s thread, so they run at its priority too.</li>
        <li>
          It is a request. Where the system refuses, the thread keeps the priority it had: no error, no panic. Linux
          raises a thread&apos;s priority only with the right permission (<C>CAP_SYS_NICE</C>, or a raised{" "}
          <C>RLIMIT_NICE</C>), and the same goes for going back to <C>Normal</C> after <C>Low</C>.
        </li>
        <li>It needs no capability: it changes only how the program&apos;s own threads share the machine.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/09-thread-priority.md" label="spec 9.9 · a thread's priority" />
        <SrcRef file="stdlib/tasks/tasks.kav" line={22} symbol="pub fn set_priority" />
        <SrcRef file="runtime/process/src/priority.rs" line={10} symbol="pub fn set_this_thread" label="the system call" />
        <SrcRef file="compiler/checker/src/stdlib.rs" line={102} symbol="set_priority" label="only on a thread of its own" />
        <SrcRef file="tests/conformance/09-concurrency/set-priority-needs-a-thread-of-its-own.kav" label="tested" />
      </div>
    </>
  ),
};
