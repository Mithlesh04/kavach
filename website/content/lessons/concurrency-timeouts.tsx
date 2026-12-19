import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";


// ---------- Timeouts & Cancellation ----------

export const timeoutsDoc: LessonDoc = {
  lead: ".timeout(d) puts a time limit on a wait, or on any call. task.cancel() and spawn … within d stop a task, even one stuck in a loop that never waits.",
  simple: <>A timeout is like deciding how long you will wait for a friend before you leave. If the wait runs past that time, you stop waiting and get an error you can handle. Cancelling is calling a helper off the job: they stop at once, even in the middle of it.</>,
  minutes: 5,
  before: ["concurrency/tasks"],
  body: (
    <>
      <Ex name="tasks/timeout" />
      <Ex name="channels/take-timeout" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A timed-out <C>.wait()</C> leaves the task running; it is still cancelled when its function returns.</li>
        <li>A <C>put</C> that timed out puts nothing.</li>
      </ul>
      <H2>A time limit on any call</H2>
      <P>
        <C>.timeout(d)</C> works on any call, not only on a wait: <C>search(3).timeout(50.ms)</C> runs the call as a
        task with <C>d</C> to finish, and waits for it. In time, it gives the call&apos;s value or error; otherwise the
        call&apos;s work stops at its next stop point, its cleanup runs, and <C>.timeout</C> fails:
      </P>
      <Ex name="tasks/timeout-any-call" />
      <P>
        It is <C>(spawn x within d).wait()</C>, so the rules of a spawned call hold. A call that changes a place, with
        an <C>inout</C> argument or a <C>push</C>, would change only the task&apos;s copy, and is refused:
      </P>
      <Ex name="tasks/timeout-inout.fails" />
      <P>A type with a <C>timeout</C> method of its own keeps it: <C>.timeout</C> on its value calls that method.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/06-timeouts-and-cancellation.md" line={122} label="spec 9.6 · a time limit on any call" />
        <SrcRef file="compiler/checker/src/spawn_parts.rs" line={120} symbol="pub(crate) fn timed_call" />
        <SrcRef file="compiler/checker/src/spawn_parts.rs" line={172} symbol="fn refuse_timed_change" />
        <SrcRef file="tests/conformance/09-concurrency/a-time-limit-on-any-call-stops-its-work.kav" label="tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-time-limit-on-a-call-runs-its-cleanup.kav" label="cleanup, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-type-keeps-its-own-timeout-method.kav" label="own method, tested" />
      </div>
      <H2>Cancelling a task</H2>
      <P><C>task.cancel()</C> stops a task, even one in a loop that never waits:</P>
      <Ex name="tasks/cancel" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The task stops at the first of these: a wait, the start of a function call, or the start of a loop&apos;s round.</li>
        <li>
          It ends there, as if every function it is in returned at once: what they hold is released, and their
          cleanup (<C>Drop</C>) runs. The tasks it spawned are cancelled too.
        </li>
        <li>
          Cancelling is not an error: <C>catch</C> and <C>match</C> don&apos;t see it, so a task can&apos;t refuse to
          stop. Only <C>.wait()</C> on a task given <C>cancel()</C> while it ran fails, with <C>the task was cancelled</C>:{" "}
          <C>t.cancel()</C>, then <C>t.wait() catch e =&gt; print(e)</C>, prints <C>the task was cancelled</C>.{" "}
          <SrcRef file="tests/conformance/09-concurrency/waiting-for-a-cancelled-task-fails.kav" label="tested" />
        </li>
      </ul>
      <P>
        <C>cancel()</C> on a task that has already ended does nothing, so <C>.wait()</C> gives its value, or its own
        error:
      </P>
      <Ex name="tasks/cancel-ended" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/06-timeouts-and-cancellation.md" line={87} symbol="A task that has already ended is not cancelled" label="spec 9.6 · an ended task" />
        <SrcRef file="tests/conformance/09-concurrency/cancelling-an-ended-task-does-nothing.kav" label="tested" />
      </div>
      <P>
        A cancel always wins, and nothing is left half-done all the same. Inside <C>Shared.update</C>, the task stops
        once the update&apos;s function returns, so the value is never half-changed. An agent&apos;s event that is cut
        short stays unfinished in its <Link href="/docs/agents/durable-agents/">journal</Link> and runs again after a
        restart. A durable write is all there or not at all, as after a crash.
      </P>
      <P>
        A function that returns cancels its tasks more gently: each stops at its next wait, so a task that only
        computes finishes its work first, and the function waits for it:
      </P>
      <Ex name="tasks/finish-at-return" />
      <H2>A task handed out of its function</H2>
      <P>
        A task given back from the function that spawned it, or put in a list, a channel or a field, was cancelled when
        that function returned. <C>.wait()</C> on it always fails, even when the task had finished its work: a task
        never gives a value after its function returned:
      </P>
      <Ex name="tasks/handed-out" />
      <P>
        Wait for a task in the function that spawns it, or use{" "}
        <Link href="/docs/concurrency/many-things-at-once/"><C>parallel_map</C></Link>. A result that a{" "}
        <C>.wait()</C> already got inside the function stays: waiting again gives it.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/06-timeouts-and-cancellation.md" line={89} symbol="result stays in the function that spawned it" label="spec 9.6 · handed out" />
        <SrcRef file="tests/conformance/09-concurrency/a-handed-out-task-that-ended-first-is-still-cancelled.kav" label="ended first, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-result-waited-for-inside-stays-after-return.kav" label="waited for inside, tested" />
      </div>
      <H2>A time limit at spawn</H2>
      <P>
        A task stuck in a loop holds its turn, so no other task runs to cancel it. <C>within d</C> after the spawned
        call or block gives it <C>d</C> to finish. Then it stops itself, as if cancelled, and <C>.wait()</C> on it
        fails:
      </P>
      <Ex name="tasks/spawn-within" />
      <P>
        The error is the same as from <C>.timeout(d)</C>. The difference: <C>.timeout(d)</C> on a wait stops only the
        wait and leaves the task running, while <C>within d</C> stops the task.
      </P>
      <P>
        The tasks it spawns get its limit too, or their own when that is sooner. So a child that only computes
        can&apos;t hold it past its time:
      </P>
      <Ex name="tasks/child-limit" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A limit of 0 or less has passed at once.</li>
        <li>A limit is measured in real time: a test&apos;s frozen clock doesn&apos;t move it.</li>
      </ul>
      <SrcRef file="tests/conformance/09-concurrency/a-time-limit-passes-on-to-spawned-tasks.kav" label="passed on, tested" />
      <Note>
        Only a program that calls <C>cancel()</C> or gives a time limit somewhere gets these checks; others pay
        nothing. A counted loop whose body runs straight through, with no call and no inner loop, gets none: it ends
        anyway, and it stays a loop the compiler can vectorize or, with{" "}
        <Link href="/docs/speed/loops-on-all-cores/"><C>on cores</C></Link>, run on all cores.
      </Note>
      <H2>Cleanup however a task ends</H2>
      <P>
        Cleanup that must run however a task ends, cancelled, failed or done, is a value whose type
        implements <Link href="/docs/memory/automatic-memory/freed-immediately/#cleanup-of-your-own-drop">Drop</Link>.
        There is no <C>defer</C> or <C>on_cancel</C> block: one way covers every exit. Here a guest is cancelled while
        it waits, and its seat still comes back:
      </P>
      <Ex name="tasks/cancel-cleanup" />
      <P>
        A panic runs them too, as it stops the task: see{" "}
        <Link href="/docs/errors/panics/containing-a-panic/">Containing a panic</Link>. The values drop in the order they
        do when functions return: the innermost call&apos;s first, and in each call the last made first. Each{" "}
        <C>drop</C> runs to its end. No cancel or time limit stops a wait in it, so one that waits long keeps the task
        that long. The one exception is a
        cancelled <C>spawn process</C> task: its process ends at once, so no <C>drop</C> in it runs (
        <Link href="/docs/concurrency/how-tasks-run/#a-process-of-its-own">A process of its own</Link>).
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/09-concurrency/cancelled-tasks-run-their-cleanup.kav" label="tested" />
        <SrcRef file="tests/conformance/09-concurrency/cancelled-tasks-drop-at-once.kav" label="native code too, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-cancelled-tasks-values-drop-last-made-first.kav" label="the order, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-drop-that-waits-in-a-cancelled-task-runs-to-its-end.kav" label="to its end, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/06-timeouts-and-cancellation.md" label="spec 9.6 · timeouts and cancellation" />
        <SrcRef file="docs/decisions/0075-cancelling-tasks.md" label="decision 0075" />
        <SrcRef file="tests/conformance/09-concurrency/a-time-limit-stops-a-stuck-task.kav" label="a time limit, tested" />
      </div>
    </>
  ),
};
