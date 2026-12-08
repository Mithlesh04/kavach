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
// runs today is taught here; the spec's "Not built yet" list is named,
// not shown working.

const SPEC = "docs/spec/02-types/22-streams.md";
const TESTS = "tests/conformance/02-types";

export const streamsDoc: LessonDoc = {
  lead: "A Stream<T> gives its items one at a time, so only the item being worked on is in memory. A list, a range or a channel's receiver can be given where a stream is expected.",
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
      <H2>Methods</H2>
      <P>A stream has the list methods that read the items in order, with the same names:</P>
      <Table
        header={["Method", "What it does", "Example", "Result"]}
        rows={[
          ["`map`, `filter`", "Give a new stream; nothing is read yet (in native code, read it where it is written)", "`xs.filter(x => x > 0)`", "a `Stream<Int>`"],
          ["`sum`, `count`", "Read every item and add or count", "`total(1..=5)` above", "`15`"],
          ["`any`, `find`", "Read until the answer is known, then stop", "`s.map(seen).any(x => x == 2)`", "`true`, after reading 1 and 2"],
          ["`to_list()`", "Read every item and keep them all in a list", "`xs.map(x => x * 2).to_list()`", "`[2, 4, 6]`"],
          ["`for`", "Read each item in turn", "`for x in s.map(seen)`", "one item through every step at a time"],
        ]}
      />
      <P>
        <C>all</C> and <C>for_each</C> read a stream too, and so does <C>find_index</C> in <C>kavach run</C>. Every
        result above comes from the samples on this page.
      </P>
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
      <P>A stream given where a list is expected is refused the same way:</P>
      <Ex name="streams/not-a-list.fails" />
      <H2>Read once</H2>
      <P>
        A stream is read once. Reading it again, with a second method, a second <C>for</C>, or in a loop that comes
        round again, is a compile error that says to keep it with <C>to_list()</C>:
      </P>
      <Ex name="streams/read-once.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>s.map(f)</C> reads <C>s</C>, so <C>s.map(f)</C> followed by <C>s.count(g)</C> reads it twice.</li>
        <li>Giving a stream to a variable or a parameter gives it away: the old name can&apos;t be read after that.</li>
        <li>Only steps that can run one after the other count. Reading a stream in each arm of an <C>if</C> reads it once:</li>
      </ul>
      <Ex name="streams/each-arm" />
      <P>
        A variable, a parameter, a result and a record&apos;s field can hold a stream. A list, dict, set or tuple
        can&apos;t yet, and neither can a lambda or a task:
      </P>
      <Ex name="streams/in-a-lambda.fails" />
      <Note>
        <strong>Not built yet:</strong> files and network bodies as streams. Today <C>fs.lines</C> and{" "}
        <C>fs.chunks</C> give types of their own, <C>Lines</C> and <C>Chunks</C>, which only a <C>for</C> reads (see{" "}
        <Link href="/docs/standard-library/files/reading/">Reading files</Link>). Also still to come:{" "}
        <C>r.body_chunks()</C>, <C>json.items</C>, slices of a stream, failed reads sent to the statement&apos;s{" "}
        <C>try</C> or <C>catch</C>, endless ranges refused as streams, and the compile errors for printing, comparing
        and indexing a stream: today printing one gives <C>[1, 2]</C> in <C>kavach run</C> but <C>Reader</C> in native
        code. In native code these are not built yet: a step kept in a value (<C>const m = s.map(f)</C>, read later),
        and <C>flat_map</C>, <C>enumerate</C>, <C>contains</C>, <C>index_of</C>, <C>min</C>, <C>max</C> and{" "}
        <C>join</C> on a stream. <C>find_index</C> on a stream gives <C>0</C> for any item it finds in native code
        today, a bug being fixed.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.22 · streams" />
        <SrcRef file="docs/decisions/0177-streams.md" label="decision 0177" />
        <SrcRef file="compiler/checker/src/streams.rs" line={68} symbol="fn stream_method" label="a stream's methods" />
        <SrcRef file="compiler/checker/src/streams_once.rs" line={19} symbol="fn check_streams_once" label="read once" />
        <SrcRef file="compiler/interp/src/streams.rs" line={64} symbol="fn pull" label="one item at a time" />
        <SrcRef file={`${TESTS}/a-list-a-range-or-a-receiver-is-a-stream.kav`} label="a list, a range, a receiver, tested" />
        <SrcRef file={`${TESTS}/a-stream-reads-each-item-through-every-step.kav`} label="one item at a time, tested" />
        <SrcRef file={`${TESTS}/a-stream-is-read-once.kav`} label="read once, tested" />
      </div>
      <WhatIsTested number="2.22" />
    </>
  ),
};
