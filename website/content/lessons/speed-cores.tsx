import Link from "next/link";
import { CoresSplit } from "@/components/cores-split";
import { C } from "@/components/inline-code";
import { RaceChart } from "@/components/race-chart";
import { SrcRef } from "@/components/src-ref";
import { VerifyBlock } from "@/components/verify-block";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { LoopOnServer } from "./server-runs";
import { Table } from "./spec-table";

// ---------- Loops on All Cores ----------

export const coresDoc: LessonDoc = {
  lead: "Every loop runs on one core, in order, unless you write on cores before it. Then its rounds may be shared between the cores, and the compiler checks that the answer is the one-core answer, exactly. In 1.0, long loops that add up a total are the ones that are spread.",
  simple: <>Like a pile of exam papers marked by several teachers: each takes the next small stack until none are left, and the totals are added at the end. You ask for it with <C>on cores</C>, and Kavach agrees only when the answer comes out exactly the same.</>,
  minutes: 6,
  before: ["basics/for-loop", "speed/how-kavach-is-fast"],
  body: (
    <>
      <CoresSplit />
      <P>
        A plain <C>for</C> runs on one core, in order, as in C, Go, Rust and JavaScript. Write <C>on cores</C>{" "}
        before it, and its rounds may be cut into ranges, each core taking the next free range until none are left.
        In Kavach 1.0 that happens for long loops that add up a total. Other loops may have <C>on cores</C> too, and many of them
        run on one core for now: <Link href="#when-it-uses-the-cores">When it uses the cores</Link> has the limits.
      </P>
      <P>
        Here each round adds a whole number into a <C>let</C> with <C>+=</C>. Each range is summed on its own, and the
        sums are added at the end, since whole numbers add up the same in any grouping:
      </P>
      <Ex name="speed/sub-sum" />
      <P>
        <C>total = total + n</C> is the same as <C>total += n</C>. A sum kept modulo a number written in the code
        works too, as whole numbers give the same remainder in any grouping:
      </P>
      <Ex name="speed/cores-modulo" />
      <P>
        Native code spreads that one over the cores only where the compiler proves no part is negative; elsewhere it
        runs in order. The answer is the same either way.
      </P>
      <P>
        A round may also write its own item of a list, <C>ys[i]</C>. The compiler checks that no two rounds can reach the
        same one. Many loops that fill a list run on one core for now:
      </P>
      <Ex name="speed/sub-elementwise" />
      <P>
        In <C>for (i, x) in xs.enumerate()</C>, the index <C>i</C> names the round&apos;s own slot in the same way:
      </P>
      <Ex name="speed/cores-enumerate" />
      <P>
        An overflow is still caught at the plain loop&apos;s round. The program stops with the same message the
        loop gives on one core:
      </P>
      <Ex name="speed/cores-overflow.panics" />
      <H2>When it uses the cores</H2>
      <P>
        <C>on cores</C> allows a loop to use the cores. It doesn&apos;t promise that it does, nor how fast it is. Today a
        loop is spread when all of these hold. Others may run on one core, in order, with the same answer:
      </P>
      <Table
        header={["What", "Spread over the cores", "May run on one core, for now"]}
        rows={[
          ["How it is built", "`kavach build`, through LLVM", "`kavach run`, and a build through Cranelift"],
          ["How long it is", "65,536 rounds or more", "Anything shorter, such as a small example"],
          ["What a round does", "Adds to a total, in simple steps: `total += i * i % 7`, or fills the slots of a list the same function made", "Chooses with `if`, calls a function that has a loop, or may leave early"],
        ]}
        wrapFirst
      />
      <P>
        Where the range ends doesn&apos;t matter: its ends are worked out once, before the loop, so <C>0..n</C>,{" "}
        <C>0..n * 2</C> and <C>0..xs.len()</C> spread alike. Later versions may spread more loops, with no change to your
        code. Build with <C>KAVACH_PAR_LOG=1</C>, and it names each loop it spread, and each long loop it left on one
        core: <C>[par] main: the loop on line 12 runs on one core</C>. To know how much faster it is, time the program
        once with <C>KAVACH_CORES=1</C> and once without.
      </P>
      <P>
        For rounds that each do a lot of work in a function of yours, use{" "}
        <Link href="/docs/concurrency/many-things-at-once/">parallel_map</Link> or <C>spawn cores</C> instead: those run any
        code on several cores.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.9 · which loops are spread today" />
        <SrcRef file="compiler/passes/src/par/analyze.rs" symbol="pub(super) fn eligible" label="what a round may do" />
        <SrcRef file="compiler/passes/src/par.rs" symbol="fn big_enough" label="the ranges it takes" />
        <SrcRef file="runtime/native/src/rt_par.rs" symbol="const MIN_ROUNDS" label="65,536 rounds" />
      </div>
      <H2>What on cores refuses</H2>
      <P>
        Only three kinds of change keep the one-core answer: writing the round&apos;s own slot (<C>out[i]</C>, where{" "}
        <C>i</C> is the loop&apos;s name or its <C>enumerate()</C> index), writing its own row of a grid kept in one
        list (<Link href="#a-grid-kept-in-one-list">below</Link>), and adding whole numbers into a <C>let</C>.
        Anything else is a compile error
        that says why. <C>print</C> would show the rounds in a different order on each run:
      </P>
      <Ex name="speed/cores-print.fails" />
      <P>Adding floats in another order changes their last bits, so a float <C>+=</C> is refused, with the fix:</P>
      <Ex name="speed/cores-float.fails" />
      <P>
        Any other change to something every round shares is refused too. Here the last multiple of 7 depends on which
        round runs last:
      </P>
      <Ex name="speed/cores-shared.fails" />
      <P>
        For each of these, keep the plain loop, or collect each round&apos;s value in its own slot and finish the work
        after the loop. A round may read anything.
      </P>
      <H2>How many cores</H2>
      <P>
        A loop that is spread uses all the cores the program may use. <C>on cores(n)</C> asks for at most <C>n</C>; asking
        for more than the machine has uses all it may, so the same program runs on any machine. These two loops are short, so
        they show only how it is written:
      </P>
      <Ex name="speed/cores-count" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The program&apos;s cap is all the machine&apos;s cores, or fewer: <C>cores = 4</C> under <C>[run]</C> in <C>kavach.toml</C>, or <C>KAVACH_CORES=4</C> when it starts, which wins when both are set. <C>KAVACH_CORES=1</C> keeps every loop on one core. <C>KAVACH_CORES=0</C>, or text that isn&apos;t a number, stops the program before <C>main</C> runs, with exit code 2.</li>
        <li>Asking for more cores than the machine has uses all it has. With <C>KAVACH_PAR_LOG</C> set, the program says so once, the first time it needs the number, for example <C>kavach: 11 cores asked for, and this machine has 10: using 10</C>.</li>
        <li>A container or CPU limit counts: under <C>docker --cpus=2</C>, the cap is 2.</li>
        <li><C>system.cores()</C> reports the cap, so a program that sizes its work by it follows the cap too.</li>
      </ul>
      <P>A count of 0 or less is a compile error when it is written as a number, a literal or a <C>const</C> set to one:</P>
      <Ex name="speed/cores-zero.fails" />
      <P>and a panic when it is worked out while the program runs:</P>
      <Ex name="speed/cores-zero.panics" />
      <H2>Leaving early</H2>
      <P>
        <C>return</C>, <C>break</C>, <C>continue</C>, <C>fail</C> and <C>?</C> work as on one core: the first round
        in order that leaves decides, and rounds after it change nothing. To keep that promise, such a loop runs on one
        core today. Here the first item over 998 is at 999:
      </P>
      <Ex name="speed/cores-early" />
      <H2>Nested loops</H2>
      <P>
        <C>on</C> covers the one loop after it. A loop inside it runs on one core in each round, unless it has its own{" "}
        <C>on</C>. A label comes first: <C>rows: on cores for …</C>. Here each round builds one row and writes it to its
        own slot:
      </P>
      <Ex name="speed/cores-nested" />
      <P>
        Like many loops that fill a list, this one may run on one core for now.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>while</C> can&apos;t take <C>on</C>: each round depends on the one before.</li>
        <li><C>on</C>, <C>cores</C> and <C>threads</C> are ordinary names everywhere else.</li>
      </ul>
      <H2>A grid kept in one list</H2>
      <P>
        Images and matrices are often one long list, row after row. A round may write its own row of it,{" "}
        <C>grid[row * w + col]</C> inside <C>for col in 0..w</C>, where <C>row</C> is the loop&apos;s name:
      </P>
      <Ex name="speed/cores-rows" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The parts may come in any order: <C>grid[col + w * row]</C> is the same row.</li>
        <li>
          <C>w</C> must be unable to change: a number written in the code, a <C>const</C> or a parameter. With a{" "}
          <C>let</C>, rows could overlap, so it is refused:
        </li>
      </ul>
      <Ex name="speed/cores-row-width.fails" />
      <P>
        A list is written one way in a loop: its own slots, or its rows with one <C>w</C>. Written both ways, two rounds
        could reach the same item, so that is a compile error too:
      </P>
      <Ex name="speed/cores-two-ways.fails" />
      <P>
        Like many loops that fill a list, these may run on one core for now, as the table above says.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/04-control-flow/on-cores-writes-each-rounds-own-row.kav" label="own row, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-refuses-a-list-written-two-ways.kav" label="two ways, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-refuses-a-row-whose-width-can-change.kav" label="a width that can change, tested" />
      </div>
      <H2>Rounds that wait: on threads</H2>
      <P>
        <C>on cores</C> is for rounds that compute. For rounds that mostly wait, on the network, a disk or a timer,
        write <C>on threads(n)</C>. Its rounds run at the same time, at most <C>n</C> at once, and may do I/O and print:
      </P>
      <Ex name="speed/threads-at-once" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The three waits overlap, so the loop takes about as long as the longest, not their sum.</li>
        <li>What rounds print comes in the order of their turns: the round that waits least prints first.</li>
        <li>
          The result is still the one-core result. Each round gets copies of what it reads, and its slot writes and
          whole-number sums are applied in round order, so <C>sizes</C> is <C>[0, 10, 20]</C> on every run.
        </li>
        <li>
          Each round is a task of its own, as <C>spawn thread</C> makes it. Before round <C>i</C> starts, round{" "}
          <C>i - n</C> is waited for, as <C>parallel_map</C> does, so <C>threads(1)</C> runs one round at a time.
        </li>
        <li>A loop whose body can leave early (<C>break</C>, <C>return</C>, <C>fail</C>, <C>?</C>) runs its rounds one after another, so the first round in order that leaves decides.</li>
        <li><C>threads(n)</C> may be more than the cores, as its rounds mostly wait.</li>
        <li>
          The whole program runs at most <C>[run] threads</C> rounds at once (256 by default), across all its{" "}
          <C>on threads</C> loops. At the cap, a loop waits for its own oldest round before starting another. A loop
          with no round running still starts one, so nested loops can&apos;t wait for each other forever. With{" "}
          <C>threads = 1</C>, each round ends before the next begins, whatever <C>threads(n)</C> asks.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/04-control-flow/run-threads-caps-on-threads-rounds/src/main.kav" label="[run] threads, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-threads-rounds-run-at-once.kav" label="at once, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-threads-runs-at-most-n-rounds.kav" label="at most n, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-threads-leaving-early-runs-in-order.kav" label="leaving early, tested" />
      </div>
      <H2>Before a value</H2>
      <P>
        <C>on</C> also goes before a value, to say where the work inside it runs. <C>on cores(n)</C> limits library
        work, such as a big <C>sort</C> or a matrix <C>@</C>, to at most <C>n</C> cores. <C>on cpu</C> keeps its{" "}
        <Link href="/docs/speed/gpu/">GPU maps</Link> on the CPU:
      </P>
      <Ex name="speed/on-value" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It covers the one value after it, with its whole chain of calls: in <C>on cores xs.sort().len() + 1</C>, all but the <C>+ 1</C>. It gives the same value as without it.</li>
        <li><C>on cores xs.sum(f)</C> spreads a long list&apos;s sum over the cores, with exact part sums, so even a float sum has the same bits: see <Link href="/docs/collections/grouping-and-statistics/#a-sum-on-every-core">A sum on every core</Link>.</li>
        <li>A count of 0 or less is a compile error when written as a number, and a panic when worked out while running:</li>
      </ul>
      <Ex name="speed/on-value-zero.fails" />
      <Ex name="speed/on-value-zero.panics" />
      <P>
        <C>on gpu(n) x</C> runs the GPU work of <C>x</C> on device <C>n</C>, of a machine with several GPUs: see{" "}
        <Link href="/docs/speed/gpu/choosing-a-gpu/">Choosing a GPU</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/04-control-flow/on-before-a-value-gives-the-same-value.kav" label="the same value, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-before-a-value-count-of-zero-is-an-error.kav" label="a count of 0, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-before-a-value-count-under-one-panics.kav" label="a count under 1, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/passes/src/par.rs" symbol="outlined into a chunk function" label="the compiler moves the body out" />
        <SrcRef file="runtime/native/src/rt_par.rs" symbol="fn fan_out" />
        <SrcRef file="runtime/native/src/rt_par.rs" symbol="fn run_shares" label="taking the next free range" />
      </div>
    </>
  ),
  deeper: (
    <>
      <P>
        Each range runs quietly: where the plain loop would panic, the range returns a flag instead. The runtime then
        throws the ranges&apos; work away and runs the plain loop on one core, which panics at the exact round and line
        you would have seen. Whole-number sums also record the highest and lowest each range&apos;s total reached, so a
        total that would overflow in the middle, in one-core order, is caught too.
      </P>
      <P>
        The chart is one core each: Kavach run with <C>KAVACH_CORES=1</C>, against the plain loop in the others.
        Kavach&apos;s time on this laptop is still to measure.
      </P>
      <RaceChart suite="loops" id="loop" />
      <LoopOnServer />
      <VerifyBlock suite="loops" id="loop" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.9 · where a loop runs" />
        <SrcRef file="docs/decisions/0126-loops-on-one-core-unless-on-cores.md" label="decision 0126" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-gives-the-one-core-result.kav" label="the one-core result, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-keeps-a-sum-modulo-a-number.kav" label="a sum modulo a number, tested" />
        <SrcRef file="tests/conformance/04-control-flow/on-cores-writes-the-enumerate-index-slot.kav" label="the enumerate index, tested" />
        <SrcRef file="tests/conformance/04-control-flow/big-loops-give-plain-results.kav" label="on cores(2), tested" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>A plain <C>for</C> loop, with no <C>on</C> before it, sums a million numbers. Where does it run?</>,
      options: ["On one core, in order", "On every core", "On the GPU"],
      answer: 0,
      explain: "Every loop runs on one core unless on cores says otherwise.",
    },
    {
      type: "choice",
      prompt: <>A round of an <C>on cores</C> loop hits an overflow. What does the program print?</>,
      options: ["The exact panic the one-core loop gives", "A special parallel-overflow error", "Nothing: the range is skipped"],
      answer: 0,
      explain: "The loop runs again on one core and panics at the same round, with the same message.",
    },
  ],
};
