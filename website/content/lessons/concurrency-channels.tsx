import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Limits } from "./limits";
import { Ex, H2, Note, P, Syntax } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Channels ----------

export const channelsDoc: LessonDoc = {
  lead: "A channel passes values from one task to another, in order. put adds a value, take takes the next, and close says no more will come.",
  simple: <>A channel is like a conveyor belt between two workers: one puts things on, the other takes them off in the same order. Closing it says that nothing more is coming.</>,
  minutes: 5,
  before: ["concurrency/tasks"],
  body: (
    <>
      <Syntax code={"const (send, receive) = Channel<T>(capacity: n)"} />
      <Ex name="channels/sub-pipe" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>put</C> waits when the channel already holds <C>capacity</C> values: a fast producer can&apos;t run ahead and fill memory.</li>
        <li><C>for n in receive</C> takes values until the channel is closed and empty.</li>
        <li><C>capacity</C> must be at least 1. One written as a number, or a <C>const</C> set to one, is a compile error: <C>Channel&lt;Int&gt;(capacity: 0)</C> doesn&apos;t compile. One worked out while the program runs is a panic: see below.</li>
        <li>Each value goes in as a value of its own: changing yours afterwards never changes what the taker gets. The runtime makes no copy unless one is needed. With one worker, an object goes in shared, its count raised; with several workers it is copied, as tasks on other threads must not share counts.</li>
      </ul>
      <Note>Channels are how tasks talk without sharing anything: one task produces, another consumes. There is no lock you can see, hold or wait on: a channel&apos;s own bookkeeping takes a few nanoseconds inside the runtime, and a full or empty channel parks only the task, never a thread or a core.</Note>
      <H2>What the machine does</H2>
      <P>A producer and a consumer, with room for only 2 values between them:</P>
      <Explainer id="channel" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/rt_channels.rs" line={137} symbol="struct ChanState" />
        <SrcRef file="runtime/native/src/rt_channels.rs" line={364} symbol="fn put" />
        <SrcRef file="runtime/native/src/rt_channels.rs" line={447} symbol="fn next" label="take" />
      </div>
      <H2>Putting without waiting</H2>
      <P>
        <C>send.try_put(v)</C> adds <C>v</C> if the channel has room and gives <C>true</C>. When it is full or
        closed, it gives <C>false</C> at once, and <C>v</C> is let go:
      </P>
      <Ex name="channels/try-put" />
      <P>It never waits, so one slow taker can&apos;t hold up a task that sends to many, such as a server sending news to every listener.</P>
      <SrcRef file="tests/conformance/09-concurrency/try-put-never-waits.kav" label="tested" />
      <H2>Taking without waiting</H2>
      <P>
        <C>receive.try_take()</C> gives the next value if one is there, and <C>none</C> at once when the channel is
        empty, or closed and empty. It never waits, so a task with other work, such as drawing a window&apos;s
        frames, can look for messages between its steps:
      </P>
      <Ex name="channels/try-take" />
      <P>
        Optionals don&apos;t nest, so on a <C>{"Channel<Int?>"}</C> a <C>none</C> from <C>try_take</C> may be a{" "}
        <C>none</C> that was put, or no value at all. <C>take()</C> keeps the two apart.
      </P>
      <P>
        To wait on several channels at once, use{" "}
        <Link href="/docs/concurrency/waiting-on-several-channels/"><C>select</C></Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/04-channels.md" line={26} symbol="receive.try_take()" label="spec 9.4 · try_take" />
        <SrcRef file="tests/conformance/09-concurrency/try-take-never-waits.kav" label="tested" />
        <SrcRef file="tests/conformance/09-concurrency/try-take-gives-none-once-closed.kav" label="closed, tested" />
      </div>
      <H2>When the receivers are gone</H2>
      <P>
        A receiver is gone once nothing holds it: every copy of the <C>Receiver</C> was let go, as when the task that
        held it ended. Then <C>try_put</C> gives <C>false</C>, so a task that sends to many, such as a chat room,
        sees at once that a member left:
      </P>
      <Ex name="channels/receivers-gone" />
      <P>
        <C>members.filter(m =&gt; m.try_put(…))</C> keeps the members that took the message: it drops those who left,
        and those too slow to keep up. A <C>put</C> nobody could ever take panics, and so does a <C>put</C> waiting
        for room when the last receiver goes:
      </P>
      <Ex name="channels/put-nobody-takes.panics" />
      <P>A channel&apos;s ends live to the end of their block, so the receiver above is gone once its block ends.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/09-concurrency/a-channel-with-no-receivers-takes-nothing.kav" label="tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-waiting-put-ends-when-the-receivers-go.kav" label="a waiting put, tested" />
      </div>
      <H2>One sender</H2>
      <P>
        <C>Channel&lt;T&gt;(capacity: n, one_sender: true)</C> makes a channel that only one task puts into: a fast
        lane between two tasks on different cores, such as a game&apos;s simulation handing each frame to its
        renderer. It has the same methods, and they do the same, only faster:
      </P>
      <Ex name="channels/one-sender" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Its <C>capacity</C> slots are made with the channel and never grow, so it has at most 134,217,728 of them (1 GB): a larger <C>capacity</C> panics.</li>
        <li>While there are values to take and room to put, <C>put</C> and <C>take</C> take no lock.</li>
        <li>A value only the sender holds goes over as it is, with no copy, even across cores. One the sender still holds is copied, as on any channel.</li>
        <li>Any task may <C>close</C> it, and any number of tasks may take from it. Leaving <C>one_sender</C> out, or <C>false</C>, makes an ordinary channel.</li>
      </ul>
      <P>The sender is the first task that puts. A <C>put</C> or <C>try_put</C> from any other task panics, even when that task holds a copy of the <C>Sender</C>, and even after the first one ended:</P>
      <Ex name="channels/second-sender.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/09-concurrency/04-channels.md" line={56} label="spec 9.4 · one sender" />
        <SrcRef file="runtime/native/src/rt_channels/one_sender.rs" line={28} symbol="pub struct Ring" label="the slots" />
        <SrcRef file="tests/conformance/09-concurrency/a-one-sender-channel-hands-values-across-cores.kav" label="across cores, tested" />
        <SrcRef file="tests/conformance/09-concurrency/a-second-sender-on-a-one-sender-channel-panics.kav" label="a second sender, tested" />
      </div>
      <H2>Limits and sizes</H2>
      <Ex name="channels/capacity-zero-written.fails" />
      <Ex name="channels/capacity-zero.panics" />
      <SrcRef file="tests/conformance/09-concurrency/channel-capacity-is-at-least-one.kav" label="tested" />
      <Limits id="tasks" />
    </>
  ),
};

export const putTakeDoc: LessonDoc = {
  lead: "take() gives the next value as Taken.Item(value), or Taken.Closed once the channel is closed and empty.",
  simple: <>Each <C>take()</C> hands you the next item, or tells you plainly that there is none, once the channel is closed and empty. That is how the receiver knows the work is over.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="channels/sub-take" />
      <P>
        <C>{"Taken<T> = Item(value: T) | Closed"}</C> keeps a value and the channel&apos;s end apart, even when the
        values are optional. A <C>{"Channel<Int?>"}</C> can carry <C>none</C>, and <C>none</C> taken is{" "}
        <C>Item(value: none)</C>, not <C>Closed</C>:
      </P>
      <Ex name="channels/take-none" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>for v in receive</C> takes values until <C>take()</C> gives <C>Closed</C>.</li>
        <li>
          Putting into a closed channel is a bug, so it panics: <C>`put` into a closed channel</C>. So does putting
          into one whose receivers are all gone: <C>`put` into a channel whose receivers are all gone</C>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/09-concurrency/a-sent-none-is-not-the-end.kav" label="tested" />
        <SrcRef file="docs/decisions/0097-take-gives-taken.md" label="decision 0097" />
      </div>
    </>
  ),
};

export const sendersDoc: LessonDoc = {
  lead: "Several tasks can put into one channel; close it once all of them are done.",
  simple: <>Several cooks can put dishes on the same counter. Only when every cook has finished does someone say &quot;kitchen closed&quot;, so the waiter knows no more dishes are coming.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="channels/sub-workers" />
      <P>A third task waits for both senders, then closes the channel, so the loop that takes knows when to stop.</P>
    </>
  ),
};

export const deadlockDoc: LessonDoc = {
  lead: "If every task waits and none can go on, the program stops with a clear panic instead of hanging forever.",
  simple: <>It is like waiting at a stop for a bus that will never come. Kavach notices when no task can ever move on, and stops the program with a clear message instead of letting it wait forever.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="channels/sub-deadlock.panics" />
      <P>The channel is never closed, so the loop waits for a value that can&apos;t come. Kavach sees that no task can go on, and says so. The fix: <C>send.close()</C> after the last <C>put</C>.</P>
      <P>
        A task that sleeps, waits for the network, or waits with a{" "}
        <Link href="/docs/concurrency/timeouts-and-cancellation/">time limit</Link> can still go on, so it is never part
        of a deadlock.{" "}
        <SrcRef file="tests/conformance/09-concurrency/a-wait-with-a-time-limit-is-no-deadlock.kav" label="tested" />
      </P>
    </>
  ),
};

// ---------- Waiting on Several Channels ----------
//
// Spec 9.10: select over channels' take and put, after and else.

const SELECT = "docs/spec/09-concurrency/10-select.md";
const TESTS = "tests/conformance/09-concurrency";

export const selectDoc: LessonDoc = {
  lead: "select waits on several channels at once, and runs the arm of the first wait that can go on.",
  simple: <>Like a shopkeeper listening for the door bell, the phone and the back door at the same time. Whichever rings first gets answered. Two at once? The one highest on the list goes first.</>,
  minutes: 6,
  before: ["concurrency/channels", "basics/match"],
  body: (
    <>
      <Syntax code={"select {\n    Taken.Item(order) = orders.take() => …,\n    quit.take() => …,\n    after 5.seconds => …,\n}"} />
      <Ex name="select/after" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each arm is a wait, then <C>=&gt;</C> and what to run. Only one arm runs, and the others take nothing.</li>
        <li><C>Taken.Item(order)</C> unwraps what <C>take()</C> gives, as in a <C>match</C>. With no pattern, as for <C>quit</C>, what was taken is not kept.</li>
        <li><C>break</C> in an arm leaves the loop around the <C>select</C>.</li>
      </ul>
      <P>The kinds of arm:</P>
      <ModuleTable file="09-concurrency/10-select.md" number="9.10" first="Arm" />
      <H2>The first arm wins</H2>
      <P>
        When several arms can go on at once, the one written first runs, on every run. Both jobs below are ready, and
        the urgent one always goes first. Go&apos;s <C>select</C> picks one at random instead:
      </P>
      <Ex name="select/first" />
      <P>
        So an arm whose channel always has a value keeps the arms after it from running. Write first the arm that
        should win.
      </P>
      <H2>When channels close</H2>
      <P>
        A <C>Taken.Item(…)</C> arm waits only for values. Once its channel is closed and empty, the arm is left out.
        When every arm is left out, <C>else</C> runs, so one loop can empty two channels:
      </P>
      <Ex name="select/merge" />
      <P>
        With no <C>else</C>, a <C>select</C> that has nothing left to wait for panics. It panics at once even with an{" "}
        <C>after</C>, as waiting would only hide the mistake:
      </P>
      <Ex name="select/all-closed.panics" />
      <P>
        An arm whose pattern is a plain name also takes the end of the channel, as <C>Taken.Closed</C>:
      </P>
      <Ex name="select/closed-value" />
      <H2>An arm that sets a variable</H2>
      <P>An arm can run one assignment, with no braces around it. Here <C>else</C> runs once the channel is closed and empty:</P>
      <Ex name="select/assign" />
      <SrcRef file="tests/conformance/09-concurrency/an-assignment-is-a-select-arm.kav" label="tested" />
      <H2>Putting, and never waiting</H2>
      <P>
        An arm can put too. <C>after 0.ms</C> tries each arm once and never waits, so this loop sends a frame only where
        there is room. A <C>select</C> is an expression, like <C>match</C>: it gives the value of the arm that ran:
      </P>
      <Ex name="select/put" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each arm&apos;s channel and each value to put are worked out once, in the order written, when the <C>select</C> starts. Then comes <C>after</C>&apos;s duration, any expression that gives a <C>Duration</C>.</li>
        <li>A <C>put</C> arm is never left out: a <C>put</C> into a closed channel, or one whose receivers are all gone, panics as it does alone.</li>
        <li>A cancel or a time limit stops a <C>select</C> while it waits, with nothing taken or put.</li>
      </ul>
      <H2>What the compiler checks</H2>
      <P>An arm waits with the call itself, <C>receive.take()</C> or <C>send.put(v)</C>. Nothing else can stand there:</P>
      <Ex name="select/try-take.fails" />
      <P>An <C>else</C> runs only when every arm is left out, so it needs an arm with a <C>Taken.Item(…)</C> pattern:</P>
      <Ex name="select/else-alone.fails" />
      <P>
        A <C>select</C> has at least one wait, at most one <C>after</C> and at most one <C>else</C>. It is a wait, so it
        can&apos;t be inside <Link href="/docs/memory/shared-state/"><C>Shared.update</C></Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SELECT} label="spec 9.10 · waiting on several channels" />
        <SrcRef file="docs/decisions/0226-select-over-channels.md" label="decision 0226" />
        <SrcRef file="compiler/checker/src/select.rs" line={17} symbol="fn select_arms" label="the checks" />
        <SrcRef file="compiler/interp/src/select.rs" line={123} symbol="fn select_round" label="arms tried in order" />
        <SrcRef file="runtime/native/src/rt_channels/select.rs" line={202} symbol="fn wait" label="the wait, in native code" />
        <SrcRef file={`${TESTS}/a-select-runs-the-first-arm-that-can-go-on.kav`} label="the first arm, tested" />
        <SrcRef file={`${TESTS}/a-select-leaves-out-closed-item-arms.kav`} label="closed channels, tested" />
        <SrcRef file={`${TESTS}/a-select-after-zero-never-waits.kav`} label="after 0.ms, tested" />
        <SrcRef file={`${TESTS}/a-select-put-into-a-closed-channel-panics.kav`} label="a put into a closed channel, tested" />
      </div>
    </>
  ),
};
