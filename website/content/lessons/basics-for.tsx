import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, Syntax } from "./parts";
import { Table } from "./spec-table";

// ---------- For Loop ----------

export const forDoc: LessonDoc = {
  lead: "A for loop runs a block of code once for each item: each item of a list, each number of a range, each entry of a dict.",
  simple: <>A for loop is like a teacher calling the register: go down the list of names, one by one, and do the same thing for each. You don&apos;t keep count yourself; the list says when you are done.</>,
  minutes: 5,
  before: ["basics/variables", "basics/operators"],
  body: (
    <>
      <P>
        Use <C>for</C> when you know what you are going through. When you don&apos;t know how many rounds you
        need, use a <Link href="/docs/basics/while-loop/">while loop</Link> instead.
      </P>
      <H2>Syntax</H2>
      <Syntax code={"for item in things {\n    // runs once for each item\n}"} />
      <H2>Example</H2>
      <P>Each round, <C>name</C> holds the next item of the list:</P>
      <Ex name="for/list" />
      <Note>
        There is no counter to set up, test or increase, so there is no counter to get wrong.
      </Note>
    </>
  ),
  tryIt: {
    task: <>Print the numbers 1 to 10, one per line.</>,
    answer: (
      <>
        <Ex name="for/one-to-ten" />
        <P><C>1..=10</C> includes the 10. With <C>1..10</C> the loop would stop at 9.</P>
      </>
    ),
  },
  deeper: (
    <>
      <P>
        <strong className="text-ink">No C-style loop.</strong> Kavach has no{" "}
        <C>for (i = 0; i &lt; n; i++)</C>. A range says the same thing with no condition to mistype and no step to
        forget, and when you need the position as well, <C>enumerate()</C> gives it.
      </P>
      <P>
        <strong className="text-ink">One core, unless you ask.</strong> Every loop runs on one core, in order, as in
        C, Go, Rust and JavaScript. Write <C>on cores</C> before a <C>for</C>, and its rounds run on all the
        program&apos;s cores, with exactly the one-core answer:
      </P>
      <Ex name="speed/sub-sum" />
      <P>
        Each round may only write its own slot or row, or add whole numbers into a <C>let</C>; the compiler refuses anything
        that could change the answer. See <Link href="/docs/speed/loops-on-all-cores/">Loops on All Cores</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.9 · where a loop runs" />
        <SrcRef file="docs/decisions/0126-loops-on-one-core-unless-on-cores.md" label="decision 0126" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>What does <C>for i in 1..4 {"{ print(i) }"}</C> print?</>,
      options: ["1  2  3", "1  2  3  4", "0  1  2  3"],
      answer: 0,
      explain: "The end of .. is left out; write 1..=4 to include it.",
    },
    {
      type: "order",
      prompt: <>Build a loop that prints each fruit: click the lines into order.</>,
      lines: ['for fruit in ["mango", "fig"] {', "    print(fruit)", "}"],
      explain: "Open the loop, do the work, close the block.",
    },
  ],
};

export const forListDoc: LessonDoc = {
  lead: "Loop over a list: the block runs once per item, in order, and the name you choose holds the item.",
  simple: <>Like taking things out of a shopping bag one at a time, first to last. The name you choose is your hand: each round, it holds the thing you are working with.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="for/list" />
      <P>
        Lists get their own page in <Link href="/docs/collections/lists/">Collections</Link>; here you only need
        the square brackets. A loop inside a loop goes through a list of lists:
      </P>
      <Ex name="for/nested" />
      <H2>The loop&apos;s name can&apos;t change</H2>
      <P>
        The name holds this round&apos;s item, and it is a <C>const</C>: assigning to it is a compile error. Work out
        a new value in a <C>let</C> of its own instead:
      </P>
      <Ex name="for/name-is-const.fails" />
      <H2>The list as it was</H2>
      <P>
        A <C>for</C> walks the list as it was when the loop began. Items pushed while it runs are kept, but this loop
        doesn&apos;t visit them, so it can&apos;t run forever:
      </P>
      <Ex name="for/push-while-looping" />
      <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.4 · for" />
    </>
  ),
};

export const forRangeDoc: LessonDoc = {
  lead: "Loop over a range of numbers: .. leaves the end out, ..= puts it in.",
  simple: <>A range is a run of numbers, like the house numbers along a street. You choose whether the last number is included or left out.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="for/range" />
      <P>
        <C>0..3</C> is 0, 1, 2. <C>1..=3</C> is 1, 2, 3. Ranges that leave the end out join without overlap:{" "}
        <C>0..n</C> then <C>n..m</C> never counts <C>n</C> twice.
      </P>
      <P>
        A range whose end comes before its start holds nothing, so <C>for i in 3..1</C> runs no round. To count
        down, slice the list backwards with <Link href="/docs/collections/indexing-and-slicing/">[::-1]</Link>:
      </P>
      <Ex name="for/range-empty" />
      <H2>One past the end</H2>
      <P>
        A list&apos;s last index is <C>len() - 1</C>, so a loop to <C>..=items.len()</C> reads one item too many and
        panics on its last turn. The compiler warns before it runs:
      </P>
      <Ex name="for/one-past.warns" />
      <P>
        Write <C>0..items.len()</C>, or better, <C>for item in items</C>, which can&apos;t go past the end. A loop that
        changes the list, or reads it at another index, gets no warning.
      </P>
      <H2>A range has list methods</H2>
      <P>
        A range reads like the list of its numbers, in order. So the{" "}
        <Link href="/docs/collections/lists/">list methods</Link> that read a list work on it too, with no list made
        first. <C>to_list()</C> makes that list when you need one:
      </P>
      <Ex name="for/range-methods" />
      <P>
        Methods that change a list, such as <C>push</C>, <C>pop</C> and <C>remove</C>, are not a range&apos;s: a range is always the
        same numbers.
      </P>
      <P>
        <C>to_list()</C> of a range too big for one go, past 1 GB of numbers, fails with a <C>MemoryError</C>. The
        methods above need no list, so they work on a range of any size. See{" "}
        <Link href="/docs/errors/running-out-of-memory/">Running out of memory</Link>.
      </P>
      <SrcRef file="tests/conformance/02-types/ranges-have-list-methods.kav" label="range methods, tested" />
      <H2>A range is a value</H2>
      <P>
        A variable, a list or a lambda&apos;s parameter can hold a range. A <C>for</C> and the methods read it as they
        read <C>a..b</C> written in place:
      </P>
      <Ex name="for/range-value" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A range prints its start and its end left out, so <C>1..=3</C> prints <C>1..4</C>.</li>
        <li>Two ranges are equal when their starts are equal and their ends, counted as left out, are equal: <C>0..=1 == 0..2</C> is <C>true</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" line={216} symbol="A range is a value" label="spec 2.2 · a range is a value" />
        <SrcRef file="tests/conformance/02-types/a-range-in-a-variable-reads-as-its-numbers.kav" label="held in a value, tested" />
        <SrcRef file="tests/conformance/02-types/a-range-prints-its-end-left-out.kav" label="printing, tested" />
        <SrcRef file="tests/conformance/02-types/ranges-are-equal-by-start-and-end-left-out.kav" label="equality, tested" />
      </div>
      <P>
        A range&apos;s type is written <C>Range&lt;T&gt;</C>, where <C>T</C> is the whole-number type it counts:{" "}
        <C>Range&lt;Int&gt;</C>, <C>Range&lt;UInt8&gt;</C>. So a parameter, a result, a record&apos;s field, a
        list&apos;s item or a dict&apos;s value can be a range, and <C>0..n</C> goes in as written:
      </P>
      <Ex name="for/range-type" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Range</C> is built in, so it needs no <C>use</C>.</li>
        <li>In JSON a range is written as its printed form, <C>&quot;2..5&quot;</C>. This goes one way only: <C>json.decode</C> of a type that holds a range is a compile error.</li>
        <li>A range that never ends, such as <C>0..infinity</C>, can&apos;t be given to a <C>Range&lt;T&gt;</C>: only a <C>for</C> counts it.</li>
      </ul>
      <P>
        A range is never made into a list. <C>contains</C>, <C>index_of</C>, <C>get</C>, <C>len</C>,{" "}
        <C>is_empty</C>, <C>first</C>, <C>last</C>, <C>min</C> and <C>max</C> are worked out from its ends, and a
        method with a function, such as <C>sum</C>, counts as a <C>for</C> does. So a billion numbers cost no memory:
      </P>
      <Ex name="for/range-reads" />
      <P>A range counts whole numbers only, so <C>Range&lt;Float&gt;</C> is a compile error:</P>
      <Ex name="for/range-float.fails" />
      <P>So its numbers are <C>Int</C>s, whatever you use them for. Beside a <C>Decimal</C>, convert them:</P>
      <Ex name="for/range-decimal.fails" />
      <SrcRef file="tests/conformance/01-basics/a-range-counts-whole-numbers-whatever-they-are-used-for.kav" label="tested" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" line={234} symbol="A range's type" label="spec 2.2 · a range's type" />
        <SrcRef file="docs/spec/02-types/12-json.md" line={87} symbol="ranges (2.2)" label="spec 2.12 · a range in JSON" />
        <SrcRef file="compiler/resolver/src/prelude.rs" line={35} symbol="Range" label="Range, in the prelude" />
        <SrcRef file="compiler/checker/src/written.rs" line={4} symbol="fn written_range" label="Range<T> checked" />
        <SrcRef file="runtime/native/src/rt_json_write.rs" line={408} symbol="kavach_kir::RANGE" label="its JSON, in native code" />
        <SrcRef file="tests/conformance/02-types/a-range-type-is-written-range-of-its-numbers.kav" label="Range<T>, tested" />
        <SrcRef file="tests/conformance/02-types/a-range-of-floats-is-not-a-type.kav" label="Range<Float>, tested" />
        <SrcRef file="tests/conformance/02-types/json-of-a-range-is-its-printed-form.kav" label="JSON, tested" />
        <SrcRef file="tests/conformance/02-types/json-decode-of-a-range-is-a-compile-error.kav" label="no decode, tested" />
      </div>
      <H2>Counting with no end</H2>
      <P>
        <C>1..infinity</C> counts 1, 2, 3, … until something leaves the loop: <C>break</C>, <C>return</C> or{" "}
        <C>fail</C>. Use it when you don&apos;t know how many turns you need, such as retrying until something works:
      </P>
      <Ex name="for/no-end" />
      <P>
        <C>infinity</C> is a <C>Float</C>, the same value as <C>math.inf</C>. Writing it says an endless loop is meant,
        so it gets no warning. The count is an <C>Int</C>, and it runs on one core. Counting past the largest{" "}
        <C>Int</C> panics, as <C>i + 1</C> would.
      </P>
      <P>A range always has an end, so leaving it off is a compile error that says what to write:</P>
      <Ex name="for/no-end-needs-infinity.fails" />
      <P>
        Only a <C>for</C> counts a range that never ends. Anything else, such as <C>map</C>, would make a list that
        never ends:
      </P>
      <Ex name="for/no-end-only-for.fails" />
      <P>
        A slice with an end is the one other use: <C>(a..infinity)[k:n]</C> is the list of the numbers at positions{" "}
        <C>k</C> up to <C>n</C>, as if the range were the list <C>[a, a + 1, …]</C>, and no endless list is made:
      </P>
      <Ex name="for/no-end-slice" />
      <P>
        The slice counts from the start, as there is no end to count from. So a slice without an end, <C>#k</C>, a
        written negative number and a negative step are compile errors:
      </P>
      <Ex name="for/no-end-slice-open.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.4 · counting with no end" />
        <SrcRef file="tests/conformance/01-basics/a-range-that-never-ends-is-not-a-list.kav" label="only a for, tested" />
        <SrcRef file="tests/conformance/01-basics/a-slice-of-a-range-that-never-ends-is-a-list.kav" label="a slice, tested" />
        <SrcRef file="tests/conformance/01-basics/a-slice-of-a-range-that-never-ends-needs-an-end.kav" label="needs an end, tested" />
        <SrcRef file="tests/conformance/04-control-flow/an-endless-for-runs-on-one-core.kav" label="one core, tested" />
        <SrcRef file="tests/conformance/04-control-flow/counting-past-the-largest-int-panics.kav" label="past the largest Int, tested" />
      </div>
    </>
  ),
};

export const forMapDoc: LessonDoc = {
  lead: "Loop over a dict: each round gives a key and its value together.",
  simple: <>A dict is like a notebook of names and phone numbers, written down as you meet people. Looping over it gives you each name together with its number, one entry at a time, in the order they were written.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="for/map" />
      <P>
        <C>(name, age)</C> takes each entry apart into its two halves. The entries come in the order they were
        added, every time.
      </P>
    </>
  ),
};

export const forApartDoc: LessonDoc = {
  lead: "The name of a for can take each item apart: for {title, price} in books gives two names each round.",
  simple: <>Like unpacking each parcel as it comes off the belt: instead of holding the whole parcel and reaching into it, you get its parts in your hands, each with its own name.</>,
  minutes: 3,
  before: ["basics/variables/destructuring"],
  body: (
    <>
      <Ex name="for/take-apart" />
      <P>
        The patterns are those of <Link href="/docs/basics/variables/destructuring/">const</Link>, with the same
        rules, and they go inside each other:
      </P>
      <Table
        header={["Each item is", "Written", "Example", "The first round gives"]}
        rows={[
          ["A list", "Brackets, by position", "`for [name, role = \"guest\"] in …`", "`name` is `\"Anna\"`, `role` is `\"admin\"`"],
          ["A list", "`...rest` takes the items left", "`for [first, ...rest] in …`", "`first` is `1`, `rest` is `[2, 3]`"],
          ["A record or a dict", "Braces, by field name or key", "`for { title, price: cost } in books`", "`title` is `\"Emma\"`, `cost` is `12`"],
          ["A record", "Its type's name", "`for Point(x, y) in points`", "the point's `x` and `y`"],
          ["A pair, as a dict gives", "Round brackets", "`for (region, { total }) in …`", "`region` is `\"north\"`, `total` is `120`"],
        ]}
      />
      <P>
        A list may be shorter than the pattern. So a name in <C>[ ]</C> is optional, as <C>name</C> and <C>first</C>{" "}
        are above, unless it has a default, as <C>role</C> has.
      </P>
      <H2>It must fit every item</H2>
      <P>
        A pattern that may not match, such as one with a number in it or one variant of a union, is a compile error.
        Use <Link href="/docs/basics/match/">match</Link> inside the loop for that:
      </P>
      <Ex name="for/take-apart-may-not-match.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/04-control-flow.md" label="spec 4.4 · for" />
        <SrcRef file="docs/spec/01-basics/12-destructuring.md" label="spec 1.12 · destructuring" />
        <SrcRef file="tests/conformance/04-control-flow/a-for-may-take-lists-and-records-apart.kav" label="lists, records and dicts, tested" />
        <SrcRef file="tests/conformance/04-control-flow/for-takes-items-apart-by-a-record-pattern.kav" label="by the type's name, tested" />
        <SrcRef file="tests/conformance/04-control-flow/a-for-pattern-must-match-every-item.kav" label="refused patterns, tested" />
      </div>
    </>
  ),
};

export const forIndexDoc: LessonDoc = {
  lead: "When you need each item's position too, loop over list.enumerate().",
  simple: <>Like numbering the lines of a list as you read it: you get each item together with its position. Positions start at 0, not 1.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="for/index" />
      <P>Positions start at 0. You get the position and the item together, with no counter of your own.</P>
    </>
  ),
};

export const forTimesDoc: LessonDoc = {
  lead: "To repeat a block a number of times without using the number, name it _.",
  simple: <>Like stirring a pot a set number of times: you only care that it happens that many times, not which stir you are on. <C>_</C> says the number isn&apos;t needed.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="for/times" />
      <P>
        <C>_</C> says &quot;I don&apos;t need this value&quot;: it never becomes a variable, and a reader sees at
        once that the number itself doesn&apos;t matter.
      </P>
    </>
  ),
};
