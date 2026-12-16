import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specTables } from "@/lib/spec-tables";
import { Files, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Boards ----------
//
// Spec 10.19 and decision 0222: programs for microcontrollers, through a
// board package, under the no_heap profile. Running one needs QEMU, so
// the programs that build are .shown (kavach check, which applies the
// profile too) and the refusals are .fails. Each sample carries a copy of
// the test board, tests/boards/lm3s6965.

const SPEC = "10-modules-and-packages/19-boards.md";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";
const board = loadProject("boards/readings.shown", ["board/kavach.toml", "board/src/lib.kav"]);

/** The table of spec 10.19 whose first column is headed `first`. */
function boardTable(first: string) {
  const t = specTables(SPEC, "10.19").find((x) => x.header[0] === first);
  if (!t) throw new Error(`spec 10.19: no table headed ${first}`);
  return <Table header={t.header} rows={t.rows} />;
}

export const boardsDoc: LessonDoc = {
  lead: "Kavach builds programs for microcontrollers, boards with no operating system and a few kilobytes of memory. A board package says how the board starts, and the no_heap profile keeps every value where its size is known when the program is built.",
  simple: <>A microcontroller is a tiny computer inside a toy, a thermostat or a car&apos;s door. It has no operating system and very little memory. A Kavach program for one keeps every value in a box whose size is known before it runs, so it can never run out of memory halfway.</>,
  minutes: 7,
  before: ["memory/hardware-registers", "tools/packages"],
  body: (
    <>
      <P>
        Name a board package under <C>[build] board</C>, and <C>kavach build</C> writes <C>blink.elf</C> for that
        board. Naming a board is the only switch. The program uses a list with a limit, so its size is known:
      </P>
      <Files name="boards/readings.shown" first={["kavach.toml"]} terminal={false} />
      <ul className={list}>
        <li><C>kavach build</C> builds it for the board, through LLVM, with the <C>no_heap</C> profile. On the test board, in the QEMU emulator, it prints <C>sum: 30</C>, then <C>[0, 3, 6, 9, 12]</C>.</li>
        <li><C>kavach run</C> builds it and runs it with the board&apos;s <C>run</C> command, an emulator such as QEMU. A board without one can&apos;t be run this way, and <C>kavach run</C> says so, with exit code 1.</li>
        <li><C>kavach check</C> applies the profile too, so an editor shows its errors.</li>
        <li><C>kavach test</C> runs on your own machine, with the whole language: tests may use lists and text without a limit.</li>
        <li>A template given straight to <C>print</C> or <C>panic</C> is written piece by piece, so no text is made.</li>
      </ul>
      <H2>What no_heap allows</H2>
      <P>Values whose size is known when the program is built:</P>
      {boardTable("Allowed")}
      <ul className={list}>
        <li>Allowed values are kept by value: in registers, on the stack, and module constants in read-only data. Copying a list copies its items.</li>
        <li>Functions, loops, <C>if</C>, <C>match</C>, errors, <Link href="/docs/errors/contracts/">contracts</Link>, <Link href="/docs/memory/arenas/">arenas</Link>, <Link href="/docs/memory/hardware-registers/">registers</Link> and <Link href="/docs/other-languages/calling-c/">C functions</Link> taking and giving plain values all work.</li>
        <li><C>print</C> writes through the board, and needs <C>Console</C> as everywhere.</li>
      </ul>
      <P>
        A list literal such as <C>[2, 3, 5]</C> has a length known when building, so it is allowed while it never
        grows. Growing it is an error at that line:
      </P>
      <Files name="boards/grows.fails" first={["src/main.kav"]} outcome="refused" />
      <P>
        Each refusal on this page has the code{" "}
        <Link href="/docs/reference/compiler-messages/board/"><C>board</C></Link>.
      </P>
      <P>A function as a value, such as a lambda, is refused too:</P>
      <Files name="boards/lambda.fails" first={["src/main.kav"]} outcome="refused" />
      <P>The profile also forbids:</P>
      <ul className={list}>
        <li><C>alloc</C> and <C>free</C>, which use C&apos;s heap;</li>
        <li><C>parallel_map</C> and <C>on cores</C>;</li>
        <li>every capability but <C>Console</C>, <C>ask</C>, and anything else that needs an operating system.</li>
      </ul>
      <P>
        It covers every function <C>main</C> reaches, other packages&apos; too. A function in another package that
        needs the heap is reported at the call in your package that reaches it. The check reads the program before any
        optional pass runs, so an optimization never decides whether a program builds.
      </P>
      <H2>Lists of records</H2>
      <P>
        A list&apos;s items are numbers, <C>Bool</C>s, <C>Char</C>s, or records, tuples, unions and optionals of
        those. Each item is kept in place, one after another:
      </P>
      <Files name="boards/records.shown" first={["src/main.kav"]} terminal={false} />
      <P>
        A list is kept on its own, not inside a record, a union or another list, and a function can&apos;t give one
        back yet.
      </P>
      <H2>Text on a board</H2>
      <P>
        Text made while the program runs needs a size known when it is built: <C>String&lt;max: n&gt;</C>, text of at
        most <C>n</C> bytes. The variable holds those bytes itself, and what is given to it is written straight into
        them, piece by piece:
      </P>
      <Files name="boards/text.shown" first={["src/main.kav"]} terminal={false} />
      <ul className={list}>
        <li>A text literal stays in the program&apos;s read-only data, so <C>const name = &quot;pump&quot;</C> needs no limit.</li>
        <li>Text that doesn&apos;t fit panics, as everywhere: <C>{"text of 40 bytes doesn't fit String<max: 32>"}</C>.</li>
        <li>These work: <C>len</C>, <C>is_empty</C>, <C>is_full</C>, <C>==</C>, <C>!=</C>, <C>starts_with</C>, <C>ends_with</C>, <C>contains</C>, slices <C>s[a:b]</C>, and <C>for c in s.chars()</C>. A slice is the same bytes, read where they are.</li>
        <li>Text may be a field of a record, a union, a tuple or an optional, and a function takes it as a parameter.</li>
      </ul>
      <P>A function that gives text back says how large it can be, because the caller sets the room aside. Without it:</P>
      <Files name="boards/text-size.fails" first={["src/main.kav"]} outcome="refused" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SPEC}`} line={68} label="spec 10.19 · text on a board" />
        <SrcRef file="compiler/kir/src/by_value/text_held.rs" line={32} symbol="text given back" label="the size of a result" />
      </div>
      <H2>Tasks on a board</H2>
      <P>
        <C>spawn</C>, <C>.wait()</C> and <Link href="/docs/concurrency/channels/">channels</Link> work on one thread: a
        task runs until it waits, for a task or a channel, and then the task that became ready first runs. On the test
        board this prints <C>1</C>, <C>2</C> and <C>3</C>:
      </P>
      <Files name="boards/tasks.shown" terminal={false} />
      <ul className={list}>
        <li>Each task runs on one of <C>[build] tasks</C> stacks (4 by default) of <C>[build] task_stack</C> bytes each (2048 by default), set aside when the program is linked. A <C>spawn</C> when every stack is in use panics.</li>
        <li>When every task waits and none can go on, the program panics.</li>
        <li><C>try_put</C> and <C>try_take</C> never wait. One that finds no room, or no value, first gives the other tasks a turn, so a loop that tries again lets them run.</li>
        <li>A channel&apos;s ends must stay in the function that made it. A spawned function that fails with an error ends the program, as a panic does.</li>
        <li>A panic in any task ends the program. A panic writes <C>panic: &lt;message&gt;</C> and where it happened through the board, then stops with code 101; nothing is unwound.</li>
        <li>There is no clock yet, so no <C>time.sleep_ms</C>.</li>
      </ul>
      <P>Here the third <C>try_put</C> finds no room:</P>
      <Files name="boards/try-put.shown" first={["src/main.kav"]} terminal={false} />
      <H2>Board packages</H2>
      <P>
        A board package is a package with a <C>[board]</C> table and C files. Real boards live in packages of their
        own. This one is Kavach&apos;s test board, a Cortex-M3 that QEMU emulates:
      </P>
      <CodeBlock code={board.files[0].code} file="board/kavach.toml" also={board.files.slice(1)} />
      {boardTable("Key")}
      <P>Its C files give three things:</P>
      <ul className={list}>
        <li>the start: the vector table and the reset handler, which sets up memory and calls the program&apos;s <C>main</C>;</li>
        <li><C>kv_board_write</C>, where <C>print</C> and panics write, such as a serial port;</li>
        <li><C>kv_board_halt</C>, which ends the run on an emulator, or stops on a chip.</li>
      </ul>
      <P>
        Its Kavach code gives the rest: the chip&apos;s registers as a <C>kavach svd</C> module, and safe functions
        over them, such as <C>led.on()</C>.
      </P>
      <Note>
        Not built yet: <C>insert</C>, <C>remove</C>, <C>remove_many</C> and <C>swap</C> of a list, a list of text, a
        list inside a record or given back by a function, text&apos;s other methods, the
        check that a channel&apos;s ends stay in their function, interrupt handlers, a heap on a
        board, and boards other than the Cortex-M3 in QEMU. Writing a program to a real chip and debugging it there
        come later.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${SPEC}`} label="spec 10.19 · boards and no_heap" />
        <SrcRef file="docs/decisions/0222-embedded-no-heap.md" label="decision 0222" />
        <SrcRef file="compiler/kir/src/no_heap.rs" line={96} symbol="check" label="the profile's check" />
        <SrcRef file="tools/cli/src/board.rs" line={24} symbol="build" label="building for a board" />
        <SrcRef file="runtime/bare/src/exports.rs" label="the board's run time" />
        <SrcRef file="tests/boards/lm3s6965/c/startup.c" label="the test board's C start" />
        <SrcRef file="tools/cli/tests/boards.rs" line={321} symbol="programs_run_on_the_board" label="runs in QEMU, tested" />
        <SrcRef file="tools/cli/tests/boards.rs" line={371} symbol="what_needs_the_heap_is_refused_at_its_line" label="refusals, tested" />
      </div>
    </>
  ),
};
