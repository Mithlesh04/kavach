import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";
import { WhatIsTested } from "./tested-table";

// ---------- Streams ----------
//
// Spec 2.22 (decision 0177): a `Stream<T>` gives its items one at a time,
// so only the item being worked on is in memory. Only what the binary
// runs today is taught here; what is still to come is named, not shown.

const SPEC = "docs/spec/02-types/22-streams.md";
const TESTS = "tests/conformance/02-types";

export const streamsDoc: LessonDoc = {
  lead: "A Stream<T> gives its items one at a time, so only the item being worked on is in memory. A file's lines are one, and a list, a range or a channel's receiver can be given where one is expected.",
  simple: <>A list is a basket: every apple is in it at once. A stream is a conveyor belt: apples come past one by one, you handle each as it comes, and the belt can be as long as you like without filling the room.</>,
  minutes: 6,
  before: ["collections/lists", "functions/lambdas"],
  body: (
    <>
      <P>
        Write <C>Stream&lt;T&gt;</C> as a parameter&apos;s type, and the function reads its items in order, one at a
        time. A list, a range and a channel&apos;s <Link href="/docs/concurrency/channels/">receiver</Link> can all be
        given to it, so one function serves all three, and nothing is copied:
      </P>
      <Ex name="streams/basics" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Stream</C> is built into the language: it needs no <C>use</C>.</li>
        <li>A receiver gives its values until its channel is closed and empty, as <C>for v in receive</C> does.</li>
        <li>The list given stays as it was: the stream only reads it.</li>
      </ul>
      <H2>Where streams come from</H2>
      <Table
        header={["Written", "What it gives", "Example", "Result"]}
        rows={[
          ["`fs.lines(path)`", "A file's lines, a `Stream<String>`", "`try fs.lines(\"drinks.txt\").count(line => line == \"soda\")`", "`2` below"],
          ["`fs.chunks(path, size)`", "A file's bytes in pieces, a `Stream<Bytes>`", "`fs.chunks(\"photo.raw\", 65_536)`", "pieces of at most 65,536 bytes"],
          ["`json.items<T>(source)`", "The items of a JSON array, a `Stream<T>`", "`json.items<Order>(pieces)`", "one `Order` at a time"],
          ["`r.body_chunks()`", "The body of an HTTP request, a `Stream<Bytes>`", "`for piece in try r.body_chunks()`", "pieces as they arrive"],
          ["A list, a range, a receiver", "Its items, where a stream is expected", "`total(1..=5)` above", "`15`"],
        ]}
      />
      <Ex name="streams/file-lines" />
      <P>
        Only one line of the file is in memory at a time. More on files is in{" "}
        <Link href="/docs/standard-library/files/reading/">Reading files</Link>, and on <C>json.items</C> in{" "}
        <Link href="/docs/standard-library/json/#a-big-array-item-by-item">JSON</Link>.
      </P>
      <H2>Methods</H2>
      <P>A stream has the list methods that read the items in order, with the same names:</P>
      <Table
        header={["Method", "What it does", "Example", "Result"]}
        rows={[
          ["`map`, `filter`", "Give a new stream; nothing is read yet", "`xs.filter(x => x > 0)`", "a `Stream<Int>`"],
          ["`sum`, `count`", "Read every item and add or count", "`total(1..=5)` above", "`15`"],
          ["`fold(start, f)`", "Read every item and make one value of them, starting from `start`", "`fold(1, (product, n) => product * n)` of 2 and 4 below", "`8`"],
          ["`any`, `find`", "Read until the answer is known, then stop", "`s.map(seen).any(x => x == 2)`", "`true`, after reading 1 and 2"],
          ["`to_list()`", "Read every item and keep them all in a list", "`xs.map(x => x * 2).to_list()`", "`[2, 4, 6]`"],
          ["`for`", "Read each item in turn", "`for x in s.map(seen)`", "one item through every step at a time"],
          ["`max`, `min`", "Read every item and give the largest or smallest, or `none`", "`kept.max() ?? 0` below", "`10`"],
          ["`join(sep)`", "Read every text and join them", "`drinks().join(\", \")` below", "`soda, tea`"],
          ["`contains`, `index_of`", "Read until the value is found", "`drinks().index_of(\"tea\")` below", "`1`"],
          ["`flat_map`", "A new stream of every list the function gives", "`flat_map(n => [n, n])` below", "`[2, 2, 4, 4]`"],
          ["`enumerate`", "A new stream of positions and items", "`drinks().enumerate()` below", "`0 soda`, `1 tea`"],
        ]}
      />
      <P>
        <C>all</C>, <C>for_each</C> and <C>find_index</C> read a stream too. Every result above comes from the
        samples on this page. A step such as <C>filter</C> may be kept in a variable or given back by a function, as{" "}
        <C>evens</C> does here, and read later:
      </P>
      <Ex name="streams/more-methods" />
      <H2>One item at a time</H2>
      <P>
        Each item goes through every step before the next item is read. That is how a stream differs from a list: on a
        list, each step runs over the whole list before the next step starts:
      </P>
      <Ex name="streams/order" />
      <P>
        A method that has its answer stops reading. <C>any</C> and <C>find</C> leave the rest unread, and so does a{" "}
        <C>for</C> left with <C>break</C>. Here <C>find</C> reads one number of a range of a million:
      </P>
      <Ex name="streams/stops" />
      <H2>Keeping the items: to_list()</H2>
      <P>
        A stream holds no items, so the list methods that need all of them at once are refused: <C>len</C>,{" "}
        <C>s[i]</C>, <C>first</C>, <C>last</C>, <C>sort</C>, <C>sort_by</C>, and the{" "}
        <Link href="/docs/collections/grouping-and-statistics/">grouping and statistics</Link> methods. The message says
        what to write:
      </P>
      <Ex name="streams/every-item.fails" />
      <P>
        <C>to_list()</C> reads the stream to its end and keeps every item. So keeping a whole source in memory is always
        written down, where a reader can see it:
      </P>
      <Ex name="streams/to-list" />
      <P>Printing a stream, comparing it with <C>==</C> and reading <C>s[i]</C> need the items too, so they are refused the same way:</P>
      <Ex name="streams/print.fails" />
      <P>So is a stream given where a list is expected:</P>
      <Ex name="streams/not-a-list.fails" />
      <H2>Slices</H2>
      <P>
        A slice <C>s[a:b:step]</C> of a stream is a stream too, and its end stops reading: <C>s[:3]</C> reads at
        most three items, however long the source is:
      </P>
      <Ex name="streams/slices" />
      <P>
        Its parts count from the start. <C>#k</C> and a negative step need the whole stream, so they are errors that
        say to keep it first:
      </P>
      <Ex name="streams/slice-from-end.fails" />
      <H2>Read once</H2>
      <P>
        A stream is read once. Reading it again, with a second method, a second <C>for</C>, or in a loop that comes
        round again, is a compile error that says to keep it with <C>to_list()</C>:
      </P>
      <Ex name="streams/read-once.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>s.map(f)</C> reads <C>s</C>, so <C>s.map(f)</C> followed by <C>s.count(g)</C> reads it twice.</li>
        <li>Giving a stream to a variable, a parameter or a field gives it away: the old name can&apos;t be read after that. A record that holds one, as a <C>Response</C> does, is given away the same way, and a stream in a field is read once too.</li>
        <li>Only steps that can run one after the other count. Reading a stream in each arm of an <C>if</C> reads it once:</li>
      </ul>
      <Ex name="streams/each-arm" />
      <P>
        A variable, a parameter, a result and a record&apos;s field can hold a stream. A list, dict, set or tuple
        can&apos;t yet, and neither can a lambda or a task:
      </P>
      <Ex name="streams/in-a-lambda.fails" />
      <H2>When a read fails</H2>
      <P>
        A file or a network body can fail in the middle. When the stream is read in the statement that opens it, the
        failed read goes to the <C>try</C> or <C>catch</C> written there, as in the file sample above. The
        items before it have been worked on by then.
      </P>
      <P>
        A stream kept in a variable and read later, or given to a function, has no <C>try</C> of its own any more. A
        failed read is then a <Link href="/docs/errors/panics/">panic</Link>. So read a file in the statement that
        opens it whenever a failure matters.
      </P>
      <P>A range that never ends, <C>1..infinity</C>, is not a stream: only a <C>for</C> counts it.</P>
      <Note>
        <strong>Not built yet:</strong> in native code, <C>enumerate</C> and <C>flat_map</C> in a step kept in a
        value, and functions that can fail there.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.22 · streams" />
        <SrcRef file="docs/decisions/0177-streams.md" label="decision 0177" />
        <SrcRef file="compiler/checker/src/streams.rs" line={68} symbol="fn stream_method" label="a stream's methods" />
        <SrcRef file="compiler/checker/src/streams_once.rs" line={19} symbol="fn check_streams_once" label="read once" />
        <SrcRef file="compiler/interp/src/streams.rs" line={71} symbol="fn pull" label="one item at a time" />
        <SrcRef file={`${TESTS}/a-list-a-range-or-a-receiver-is-a-stream.kav`} label="a list, a range, a receiver, tested" />
        <SrcRef file={`${TESTS}/a-stream-reads-each-item-through-every-step.kav`} label="one item at a time, tested" />
        <SrcRef file={`${TESTS}/a-stream-is-read-once.kav`} label="read once, tested" />
        <SrcRef file={`${TESTS}/a-failed-read-goes-to-the-statements-catch.kav`} label="a failed read, tested" />
        <SrcRef file={`${TESTS}/a-step-kept-in-a-value-is-read-later.kav`} label="a step kept, tested" />
        <SrcRef file={`${TESTS}/printing-comparing-or-indexing-a-stream-is-an-error.kav`} label="printing, tested" />
      </div>
      <WhatIsTested number="2.22" />
    </>
  ),
};
