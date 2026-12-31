import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject, loadSample } from "@/lib/samples";
import benchmarks from "@/data/benchmarks.json";
import { Ex, H2, Note, P, Syntax } from "./parts";

// How long `watch` waits before it returns, read from the sample.
const watchMs = (() => {
  const ms = loadSample("tasks/sub-cancel").code.match(/sleep_ms\((\d+)\)/)?.[1];
  if (!ms) throw new Error("tasks/sub-cancel: no time.sleep_ms(…) to name");
  return ms;
})();

/** How long slow and fast sleep in tasks/sub-turns, read from the sample. */
function turnSleeps(code: string) {
  const ms = (name: string) => {
    const found = code.match(new RegExp(`report\\("${name}", (\\d+)\\)`))?.[1];
    if (!found) throw new Error(`tasks/sub-turns: no report("${name}", …) to name`);
    return Number(found);
  };
  return { slow: ms("slow"), fast: ms("fast") };
}
const sleeps = turnSleeps(loadSample("tasks/sub-turns").code);

const unread = loadProject("tasks/unread-error", ["src/main.kav"]);
const alone = loadProject("tasks/spawn-alone", ["src/main.kav"]);

// The tasks benchmark's Kavach times, read from its README by build-benchmarks.
const kavachMs = (id: "parallel" | "serial") => {
  const s = benchmarks.suites.tasks.benchmarks[id].series.find((x) => x.id === "kavach");
  if (!s || s.value === null) throw new Error(`benchmarks.json: tasks/${id} has no Kavach time`);
  return s.value.toLocaleString("en-US");
};

const itemPanic = loadProject("tasks/parallel-map-panic", ["src/main.kav"]);

// ---------- Tasks ----------

export const tasksDoc: LessonDoc = {
  lead: "spawn starts a task that runs alongside the rest of the program; .wait() gets its result. There is no async and no await.",
  simple: <>A task is a job you start on the side while you keep working, like putting rice on the stove and chopping vegetables while it cooks. When you need the rice, you come back for it with <C>.wait()</C>.</>,
  minutes: 5,
  before: ["functions/functions", "errors/errors"],
  body: (
    <>
      <Syntax code={"const task = spawn work(…)\n// … other work meanwhile …\nconst result = try task.wait()"} />
      <Ex name="tasks/sub-spawn" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Any function can be spawned, and any function can wait: no function is marked <C>async</C>, so there are no two kinds of functions to keep apart.</li>
        <li>While a task waits, for the network, time or another task, the others run.</li>
        <li>Tasks are light: a server can run one per connection, many at once.</li>
      </ul>
      <P>
        <C>spawn</C> takes the call right after it. So <C>spawn count(4) * 10</C> is a task times a number, a compile
        error. Put the arithmetic inside the call, <C>spawn count(4 * 10)</C>, or multiply what <C>.wait()</C> gives:
      </P>
      <Ex name="tasks/spawn-times.fails" />
      <H2>What the task is given</H2>
      <P>
        The call&apos;s arguments are worked out at the spawn, before the task starts, as Go&apos;s{" "}
        <C>go f(x)</C> does. The task then makes the call with those values. A block after <C>spawn</C> runs whole in
        the task:
      </P>
      <Ex name="tasks/spawn-args" />
      <P>
        So a task gets only what its call is given. Working an argument out is part of the spawning code, so a panic
        there happens at the spawn&apos;s line, and no task starts:
      </P>
      <Ex name="tasks/spawn-arg.panics" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>In <C>spawn x.m(a, b)</C>, the value <C>x</C> is worked out at the spawn too, then <C>a</C> and <C>b</C>, in the order they are written.</li>
        <li>A <C>try</C> in an argument passes its error on from the spawning function. An error of the call itself comes out of <C>.wait()</C>.</li>
        <li><C>within d</C>: <C>d</C> is worked out at the spawn, after the arguments.</li>
        <li>
          Worked out in the task instead: a call through <C>?.</C>, a wait with a time limit, an <C>inout</C>{" "}
          argument, and the list, dict or set a changing method such as <C>push</C> is called on. These last two are
          places, not values: the task changes its own copy.
        </li>
      </ul>
      <P>
        A function worked out from an expression is worked out at the spawn too, first: in{" "}
        <C>spawn handler_for(kind)(job)</C>, <C>handler_for(kind)</C> and then <C>job</C>. Only the call runs in the
        task:
      </P>
      <Ex name="tasks/spawn-fn" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/01-tasks.md" label="spec 9.1 · arguments at the spawn" />
        <SrcRef file="docs/decisions/0138-spawn-arguments-first.md" label="decision 0138" />
        <SrcRef file="tests/conformance/09-concurrency/a-spawned-call-gets-its-arguments-worked-out-first.kav" label="tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-panic-in-a-spawned-argument-happens-at-the-spawn.kav" label="panic at the spawn, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-try-in-a-spawned-argument-is-the-spawners.kav" label="try, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-spawned-call-through-optional-runs-in-the-task.kav" label="?. in the task, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-spawned-function-is-worked-out-at-the-spawn.kav" label="the function first, tested" />
      </div>
      <H2>Two things at once</H2>
      <Ex name="tasks/sub-turns" />
      <P>The two sleeps overlap, so the program takes about {sleeps.slow} ms, not {sleeps.slow + sleeps.fast}. Why it prints in exactly this order is on <Link href="/docs/concurrency/taking-turns/">Taking Turns</Link>.</P>
      <H2>What the machine does</H2>
      <P>A plain <C>spawn</C> starts no thread. In native code the task runs on the thread that spawned it, with a stack of its own:</P>
      <Explainer id="spawn" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/rt_tasks.rs" line={269} symbol="fn spawn" />
        <SrcRef file="runtime/native/src/rt_coroutines.rs" line={222} symbol="pub(crate) fn start" />
        <SrcRef file="runtime/core/src/tasks/pick.rs" line={35} symbol="fn pick" />
      </div>
    </>
  ),
  tryIt: {
    task: <>Spawn three tasks that sleep 300, 100 and 200 ms and print their names. In what order do they print?</>,
    answer: <P>By how long each sleeps: the 100 ms one, then 200, then 300. A task whose wait ends first becomes ready first.</P>,
  },
  quiz: [
    {
      type: "choice",
      prompt: <>A function calls <C>time.sleep_ms(100)</C> inside a task. What do the program&apos;s other tasks do meanwhile?</>,
      options: ["They run: a waiting task gives up its turn", "They wait too", "Nothing: sleep needs an await"],
      answer: 0,
      explain: "Waiting lets other tasks run. Kavach has no await: any function can wait.",
    },
  ],
};

export const taskFailsDoc: LessonDoc = {
  lead: "A task's error comes out of .wait(), like the error of an ordinary call, and an error nobody reads is printed, not lost.",
  simple: <>If a job you handed off goes wrong, you find out when you come to collect its result, just as you would if you had done the job yourself.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="tasks/wait-error" />
      <P><C>.wait()</C> gives the task&apos;s result or its error; <C>try</C> passes it on, <C>catch</C> handles it. Calling <C>.wait()</C> again gives the same.</P>
      <H2>return and try inside a spawned block</H2>
      <P>
        In a spawned block, <C>return</C>, <C>try</C> and <C>fail</C> belong to the task, not to the function around it.{" "}
        <C>return</C> ends the task and gives its value. <C>try</C> and <C>fail</C> end it with an error, which comes
        out of <C>.wait()</C>:
      </P>
      <Ex name="tasks/return-in-spawn" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>count</C> needs no <C>!</C> for the <C>try</C> in the block: the error is the task&apos;s.</li>
        <li>The block&apos;s <C>return</C>s and its last value are of one type, here <C>Int</C>.</li>
        <li><C>break</C> and <C>continue</C> can&apos;t leave the block for a loop around it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/01-tasks.md" line={55} symbol="belong to the task" label="spec 9.1 · in a spawned block" />
        <SrcRef file="tests/conformance/09-concurrency/a-return-in-a-spawned-block-gives-the-tasks-value.kav" label="tested" />
      </div>
      <H2>An error nobody reads</H2>
      <P>
        A task that failed and is let go of before any <C>.wait()</C> read its error doesn&apos;t lose it: the error
        goes to standard error, with where the task was spawned. Then the program goes on, and its exit code
        doesn&apos;t change:
      </P>
      <CodeBlock code={unread.files[0].code} file="src/main.kav" />
      <Terminal session={unread.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          A task is let go of when the function that spawned it returns. A <C>Task</C> handed out to other code is let
          go of when its last holder lets it go; in native code, at the latest when the program ends.
        </li>
        <li>Several such tasks each print their own error, one line for each, in the order the function spawned them.</li>
        <li>An error that a <C>.wait()</C> read, as in the first example, is not printed again.</li>
        <li>
          When the program ends early, by a stop (Ctrl+C), a panic or <C>cli.exit</C>, <C>kavach run</C> and native code
          still print these errors, on a stop in the order their tasks failed, in their plain form, without the <Link href="/docs/basics/output/how-values-print/#your-own-form">Display</Link>{" "}
          the error&apos;s type gives: that code may need state the stop has already let go of. Each shows the text it had
          when its task failed, kept then, as another thread may be letting go of the task as the program ends.{" "}
          <SrcRef file="compiler/interp/src/task_errors.rs" line={66} symbol="pub(crate) fn show_on_stop" label="kavach run" />{" "}
          <SrcRef file="runtime/native/src/rt_task_errors.rs" line={42} symbol="fn keep_text" />{" "}
          <SrcRef file="runtime/native/src/rt_task_errors.rs" line={56} symbol="unread_at_exit" />{" "}
          <SrcRef file="tests/conformance/09-concurrency/an-unread-error-is-printed-when-the-program-ends-early.kav" label="tested" />
        </li>
        <li>
          An agent&apos;s event that runs again after a restart says so instead, with the event&apos;s number:{" "}
          <C>error in an event run again after a restart: …</C>. See{" "}
          <Link href="/docs/agents/audit-log/">the audit log</Link>.
        </li>
      </ul>
      <P>
        A <C>spawn</C> on a line of its own starts a task nobody waits for, as <C>go f()</C> does in Go.{" "}
        <C>spawn save(r)</C> is the same as <C>const _t = spawn save(r)</C>:
      </P>
      <CodeBlock code={alone.files[0].code} file="src/main.kav" />
      <Terminal session={alone.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The tasks are still cancelled when <C>main</C> returns. A task cancelled that way stops at its next wait; these two have none, so they finish first.</li>
        <li>An error in such a task is still printed, with where it was spawned.</li>
      </ul>
      <P>
        A <C>Task</C> kept in a name that is never used gets a warning. A name starting with <C>_</C>, as in{" "}
        <C>_saving</C> above, says nobody waits for it on purpose and silences the warning.
      </P>
      <Ex name="tasks/task-unused.warns" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/01-tasks.md" label="spec 9.1 · tasks" />
        <SrcRef file="tests/conformance/09-concurrency/errors-nobody-reads-are-printed.kav" label="an unread error, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-spawn-alone-is-waited-for-by-nobody.kav" label="a spawn alone, tested" />
      </div>
      <Note>
        A panic is not an error, but a panic in a task stops only that task: it is printed when it happens, and{" "}
        <C>.wait()</C> fails with <C>panicked: &lt;message&gt; at &lt;file&gt;:&lt;line&gt;</C>. When that error
        ends <C>main</C>, the last line doesn&apos;t print the panic again: it says{" "}
        <C>error: the panic above ended the program</C>. A panicked task nobody waits for prints its panic only once
        too: not again as an error nobody read. See <Link href="/docs/errors/panics/">Panics</Link>.
      </Note>
    </>
  ),
};

// ---------- Tasks Never Leak ----------

export const leakDoc: LessonDoc = {
  lead: "A task can't outlive the function that spawned it: when the function returns, its tasks still running are cancelled. Work that must go on belongs to a Tasks value instead.",
  simple: <>A task belongs to the function that started it, like helpers who go home when the shift ends. When the function finishes, any helper still working is stopped, so nothing keeps running unseen.</>,
  minutes: 4,
  before: ["concurrency/tasks"],
  body: (
    <>
      <Ex name="tasks/sub-cancel" />
      <P>
        <C>watch</C> spawns a ticker that would tick forever, then returns after {watchMs} ms. The ticker is cancelled at
        that moment, so nothing keeps running in the background by mistake. The values of the function&apos;s block{" "}
        <Link href="/docs/memory/automatic-memory/freed-immediately/#cleanup-of-your-own-drop">drop</Link> before its
        tasks are cancelled, and its parameters after.
      </P>
      <H2>What the machine does</H2>
      <P>Sleeping tasks hold no core, and the ticker&apos;s first tick waits one interval:</P>
      <Explainer id="ticker" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/lower/src/lower_every.rs" line={76} symbol="Stmt::Let(next, clock)" label="every_ms: the first tick" />
        <SrcRef file="compiler/lower/src/lower_tasks.rs" line={307} symbol="join_tasks" label="the wait at return" />
        <SrcRef file="runtime/core/src/tasks.rs" line={369} symbol="pub fn cancel" />
        <SrcRef file="runtime/core/src/tasks/pick.rs" line={144} symbol="wait_timeout" label="the thread waits" />
      </div>
      <H2>When one part fails, the others stop</H2>
      <Ex name="tasks/siblings" />
      <P>
        <C>try b.wait()</C> passes the error on, so <C>both</C> returns, and its other task, still sleeping, is
        cancelled before it prints. No half-finished work goes on unseen.
      </P>
      <H2>Work that is lost</H2>
      <P>
        A task nobody waits for runs only until its first wait once its function ends. When the compiler sees that the
        task surely waits, and that nothing after the <C>spawn</C> could, it warns that the rest is never done:
      </P>
      <Ex name="tasks/lost-work.warns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The name <C>_</C> doesn&apos;t silence this warning: the work after the wait is lost under any name.</li>
        <li>A task meant to run beside others, such as a ticker beside a server, gets no warning.</li>
      </ul>
      <P>
        A lambda is a function too. A task it spawns is cancelled when the lambda returns, so a list of such tasks is a
        list of cancelled ones. The compiler names what you meant,{" "}
        <Link href="/docs/concurrency/many-things-at-once/"><C>parallel_map</C></Link>:
      </P>
      <Ex name="tasks/lambda-task.warns" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/02-tasks-never-leak.md" line={9} symbol="Two warnings for work that is lost" label="spec 9.2 · the two warnings" />
        <SrcRef file="tests/conformance/09-concurrency/a-lambda-that-gives-back-its-task-warns.kav" label="tested" />
      </div>
      <H2>Work that outlives its function: Tasks</H2>
      <P>
        Some work must go on after the function that starts it returns, such as a window&apos;s worker. Give it an
        owner that lives longer: a <C>Tasks</C> value. <C>tasks.spawn(x)</C> starts a task that belongs to{" "}
        <C>tasks</C>, not to the function:
      </P>
      <Ex name="tasks/tasks-owner" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>open</C> returned before the task ran, and the task wasn&apos;t cancelled: <C>app</C> holds its owner.</li>
        <li>When the <C>Tasks</C> drops, at the end of its holder&apos;s block, its tasks still running are cancelled, then waited for. So a task still never runs unseen: it lives as long as a value you can point to.</li>
        <li>A task that fails keeps its error for <C>.wait()</C>, and doesn&apos;t cancel the others. An error nobody read is printed when the <C>Tasks</C> drops.</li>
        <li>A <C>Tasks</C> stays in the task that made it: one can&apos;t go into a spawned task, a channel or a <C>Shared</C>, so a task can never keep its own owner alive.</li>
      </ul>
      <SrcRef file="docs/decisions/0320-a-value-that-owns-tasks.md" label="decision 0320 · a value that owns tasks" />
      <P>
        A task that gives nothing is a <C>Task&lt;()&gt;</C>, so a record, a list or a parameter can keep one. Its{" "}
        <C>.wait()</C> only waits, and still says when the task failed:
      </P>
      <Ex name="tasks/task-of-nothing" />
      <SrcRef file="docs/spec/09-concurrency/01-tasks.md" line={19} symbol="A task that gives nothing" label="spec 9.1 · Task<()>" />
      <Note>
        Why it matters: in languages where tasks run on their own, a forgotten task can leak memory, hold a connection
        or write after the program thought it was done. Here the code&apos;s shape says how long every task lives.
      </Note>
    </>
  ),
};

// ---------- Many Things at Once ----------

export const manyDoc: LessonDoc = {
  lead: "list.parallel_map(f, max: n) runs f on every item in tasks of their own, at most n at a time, and gives the results in the list's order.",
  simple: <>Like a shop with a set number of counters: many items are handled at once, but never more than <C>max</C> at a time. However they finish, you get the results back in the list&apos;s order.</>,
  minutes: 3,
  before: ["concurrency/tasks", "collections/lists/map-filter-sum"],
  body: (
    <>
      <Ex name="tasks/sub-many" />
      <P>The results come back in the list&apos;s order, whichever task finishes first. Here the later pages finish first, yet the list is in order:</P>
      <Ex name="tasks/order" />
      <P>
        <C>max</C> keeps a program polite to a server: <C>urls.parallel_map(download, max: 10)</C> never has more
        than 10 downloads going at once. Without it, every task starts at once.
      </P>
      <P>
        Each task runs as <C>spawn thread</C> makes it (<Link href="/docs/concurrency/how-tasks-run/">How Tasks Run</Link>),
        so in an LLVM build (<C>kavach build</C>) the items compute on several cores at once. In{" "}
        <Link href="/docs/benchmarks/#tasks">the benchmark</Link>, eight sums of 150 million rounds each take{" "}
        {kavachMs("parallel")} ms with <C>parallel_map</C>, a thread for each sum, as the C++ version has. The same
        sums one after another, with plain <C>map</C>, are being measured again on one core. A loop that can be
        split is written <Link href="/docs/speed/loops-on-all-cores/"><C>on cores for</C></Link> instead;{" "}
        <C>parallel_map</C> is for items that can&apos;t be split like that: downloads, files, work of uneven sizes.
      </P>
      <div><SrcRef file="docs/spec/09-concurrency/03-doing-many-things-at-once.md" line={7} symbol="Each task runs as `spawn thread` makes it" label="spec 9.3" /></div>
      <H2>When an item fails or panics</H2>
      <P>
        Given a function that can fail, <C>parallel_map</C> fails with the first error in the items&apos; order. A panic
        in an item&apos;s task is printed when it happens, as any task&apos;s is, and is then a panic where{" "}
        <C>parallel_map</C> was called: the call can&apos;t fail by its type, so there is no error to give back.
      </P>
      <CodeBlock code={itemPanic.files[0].code} file="src/main.kav" />
      <Terminal session={itemPanic.output ?? ""} />
      <SrcRef file="tests/conformance/09-concurrency/parallel-map-passes-a-panic-on.kav" label="tested" />
    </>
  ),
};

// ---------- No Data Races ----------

export const racesDoc: LessonDoc = {
  lead: "Each task works on its own copy of a value, so two tasks can't change the same thing at once. To share on purpose, use Shared.",
  simple: <>Each task gets its own photocopy of a value, so two tasks never scribble on the same page at once. When they really must share, <C>Shared</C> is like one notebook that only one person may write in at a time.</>,
  minutes: 4,
  before: ["concurrency/tasks", "memory/values-not-references"],
  body: (
    <>
      <P>A lambda, and so each task, gets its own copy of <C>count</C>. Changing the copy doesn&apos;t change the outside one, and the compiler warns about it:</P>
      <Ex name="tasks/copy.warns" />
      <P>That is what makes data races impossible: there is nothing two tasks share by accident. To count across tasks, share the value on purpose with <C>Shared</C>, which locks for you:</P>
      <Ex name="tasks/sub-shared" />
      <P>
        A few values are handles, not copies: a <C>Task</C>, the two ends of a channel, a running program&apos;s{" "}
        <C>Child</C> and a network connection. Give one to another task, and both hold the same one: <C>cancel()</C> on
        a copy of a <C>Task</C> stops that one task.{" "}
        <SrcRef file="docs/spec/09-concurrency/05-no-data-races.md" line={13} symbol="handles, not copies" label="spec 9.5" />
      </P>
      <Note>
        In most languages, two threads adding to one counter can lose updates, a bug that shows up only sometimes. In
        Kavach the only shared value is a <C>Shared</C>, and its <C>update</C> takes the lock itself: there is no
        &quot;remember to lock&quot;. See <Link href="/docs/memory/shared-state/">Shared State</Link>.
      </Note>
    </>
  ),
};
