import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { RaceChart } from "@/components/race-chart";
import { SrcRef } from "@/components/src-ref";
import { VerifyBlock } from "@/components/verify-block";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Limits } from "./limits";
import { Table } from "./spec-table";

// ---------- Lists ----------

export const listsDoc: LessonDoc = {
  lead: "A list holds many values of one type, in order, under one name: [\"mango\", \"fig\"].",
  simple: <>A list is like a numbered shopping list: many things of one kind, in order, under one name. You can add to the end, and find an item by its place, where the first place is 0.</>,
  minutes: 5,
  before: ["basics/for-loop", "basics/variables"],
  body: (
    <>
      <Ex name="lists/overview" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Square brackets make a list. Its type is written <C>[String]</C>: a list of strings.</li>
        <li><C>fruits[0]</C> is the first item: positions start at 0.</li>
        <li><C>push</C> adds to the end. It changes the list, so the list must be a <C>let</C>.</li>
      </ul>
      <Note>All the items of a list have the same type. To group values of different types, use a <Link href="/docs/collections/tuples/">tuple</Link> or a <Link href="/docs/types/records/">record</Link>. Lists of lists, lists of dicts, and items of different kinds through a union are in <Link href="/docs/collections/nested-and-mixed-collections/">Nested and Mixed Collections</Link>.</Note>
      <H2>What the machine does</H2>
      <P>
        A list is two pieces of memory: a small object that knows where the items are and how many there are, and a
        buffer with the items side by side. Step through reading, adding and slicing:
      </P>
      <Explainer id="list-buffer" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/heap.rs" line={109} symbol="ListObj" />
        <SrcRef file="compiler/backend/cranelift/src/inline.rs" line={96} symbol="check_index" />
        <SrcRef file="compiler/backend/cranelift/src/inline.rs" line={294} symbol="list_push" />
        <SrcRef file="runtime/native/src/rt_slices.rs" line={35} symbol="list_part" />
      </div>
    </>
  ),
  tryIt: {
    task: <>Make a list of three numbers, add a fourth, and print how many there are.</>,
    answer: <P><C>let xs = [1, 2, 3]</C>, then <C>xs.push(4)</C> and <C>print(xs.len())</C>: <C>4</C>.</P>,
  },
  deeper: (
    <>
      <P>
        Two things make Kavach lists fast. Values never alias: a list always has one owner, so the compiler can
        keep it in registers and skip defensive copies. And lists of small items are packed, so more items fit in
        each cache line:
      </P>
      <Limits id="lists" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/flat.rs" line={64} symbol="get_item" />
        <SrcRef file="docs/decisions/0030-byte-packed-lists.md" label="decision 0030" />
        <SrcRef file="docs/decisions/0045-packed-lists-of-small-numbers.md" label="decision 0045" />
      </div>
      <RaceChart suite="loops" id="lists" />
      <VerifyBlock suite="loops" id="lists" />
    </>
  ),
};

export const makeListDoc: LessonDoc = {
  lead: "Write the items in square brackets, or start empty with a type and push. An if or a for may give items too.",
  simple: <>You can write a list out in full, like a menu printed in advance, or start with an empty one and add items as they come. An empty list must say what kind of items it will hold.</>,
  minutes: 5,
  body: (
    <>
      <Ex name="lists/sub-build" />
      <P>An empty list has no items to guess the type from, so write it: <C>let a: [Int] = []</C>.</P>
      <P>An item may be <C>none</C>. Then every item is an <Link href="/docs/types/optionals/">optional</Link>, here a <C>String?</C> and an <C>Int?</C>:</P>
      <Ex name="lists/none-items" />
      <H2>if and for inside the brackets</H2>
      <P>
        An item may be an <C>if</C> or a <C>for</C>. An <C>if</C> gives its item, or no item when its condition is
        false and it has no <C>else</C>. A <C>for</C> gives one item each round. They mix with plain items, and the
        items come in the order written:
      </P>
      <Ex name="lists/if-for-items" />
      <P>
        Each body is a plain block: its lines run in order, and its last line is the item. That last line may be an{" "}
        <C>if</C> or a <C>for</C> again, and <C>if let</C>, <C>else</C> and <C>else if</C> work as in any{" "}
        <C>if</C>:
      </P>
      <Ex name="lists/items-blocks" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Every item has the list&apos;s item type, as in a plain literal. An item of another type is an error at that item.</li>
        <li>A <C>for</C> here takes no label and no <C>on cores</C> or <C>on threads</C>.</li>
        <li>The length is known only while running, so where a list with a limit is expected, make it with <C>try</C>.</li>
      </ul>
      <Ex name="lists/items-type.fails" />
      <P>
        Each round gives an item, so <C>break</C> and <C>continue</C> can&apos;t leave the list&apos;s <C>for</C>. To
        leave an item out, put an <C>if</C> around it. A loop inside the body may still use them for itself:
      </P>
      <Ex name="lists/items-break.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" line={275} label="spec 2.2 · if and for in a list" />
        <SrcRef file="docs/decisions/0201-if-and-for-in-list-literals.md" label="decision 0201" />
        <SrcRef file="compiler/parser/src/list_items.rs" line={29} symbol="ItemsFor" />
      </div>
    </>
  ),
};

export const readListDoc: LessonDoc = {
  lead: "list[i] reads the item at position i, counting from 0; list.get(i) gives none instead of stopping.",
  simple: <>Like asking for the item on a given shelf of a numbered rack. Ask for a shelf that doesn&apos;t exist and the program stops; <C>get</C> answers &quot;nothing there&quot; instead, and you choose what to do.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="lists/index" />
      <P>
        <C>names[5]</C> on a three-item list can never work. When the compiler can see that, with a list written out
        and a number for the index, it refuses the program:
      </P>
      <Ex name="lists/index-past.fails" />
      <P>
        When the index is worked out while the program runs, the same mistake stops the program with a clear
        message instead. When a position may be past the end, <C>get</C> gives an optional, and <C>??</C> picks what
        to use then. <C>first()</C> and <C>last()</C> work the same way:
      </P>
      <Ex name="lists/sub-read" />
    </>
  ),
};

export const changeListDoc: LessonDoc = {
  lead: "list[i] = value replaces an item. The list must be a let.",
  simple: <>Like rubbing out one line of a pencil list and writing something new in its place. A <C>const</C> list is written in ink and can&apos;t be changed, so use <C>let</C>.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="lists/set-item" />
      <P>To swap two items, write <C>xs.swap(i, j)</C> (<Link href="/docs/collections/lists/swapping-items/">swapping items</Link>).</P>
      <P>Changing a <C>const</C> list is refused, with the fix:</P>
      <Ex name="lists/const-push.fails" />
    </>
  ),
};

export const addRemoveDoc: LessonDoc = {
  lead: "push and pop work at the end of a list; insert and remove work at any position; + joins two lists; filter keeps only the items you want.",
  simple: <>Adding is like putting one more thing in your basket. Filtering is like going through the basket and keeping only what passes a test you choose, and leaving the rest out.</>,
  minutes: 6,
  body: (
    <>
      <Ex name="lists/add-remove" />
      <P>
        <C>filter</C> makes a new list of the items its test is true for. Assigning it back to <C>cart</C>{" "}
        removes the rest.
      </P>
      <H2>At any position</H2>
      <P>
        <C>push</C> and <C>pop</C> work at the end. <C>insert</C>, <C>remove</C> and <C>remove_many</C> work at the
        positions you give, counted from 0. Each changes the list, so it must be a <C>let</C>:
      </P>
      <Ex name="lists/remove-insert" />
      <Table
        header={["Method", "What it does", "Example", "Result"]}
        rows={[
          ["`xs.push(item)`", "Adds at the end", "`[\"Anna\"]`, then `push(\"Liam\")`", "`[\"Anna\", \"Liam\"]`"],
          ["`xs.insert(at, item)`", "Puts `item` before position `at`; the items from there on move up by one", "`[\"Liam\", \"Maria\"]`, then `insert(1, \"Kenji\")`", "`[\"Liam\", \"Kenji\", \"Maria\"]`"],
          ["`xs.pop()`", "Takes out the last item and gives it, or `none`", "see below", "an optional"],
          ["`xs.remove(at)`", "Takes out the item at position `at` and gives it; the items after it move down by one", "`queue.remove(0)`", "`Anna`"],
          ["`xs.remove_many(places)`", "Takes out the items at several positions, a list or a range, and gives them in the order of `places`", "`queue.remove_many([2, 0])`", "`[\"Maria\", \"Liam\"]`"],
        ]}
      />
      <P>
        You don&apos;t have to use what <C>pop</C>, <C>remove</C> and <C>remove_many</C> give: <C>xs.remove(at)</C>{" "}
        alone on a line deletes the item.
      </P>
      <H2>Several at once</H2>
      <P>
        All the positions of <C>remove_many</C> mean the list as it was before the call. So{" "}
        <C>remove_many([1, 3])</C> takes <C>b</C> and <C>d</C>. Two calls of <C>remove</C> don&apos;t: after the first,
        the rest has moved down, and position 3 holds <C>e</C>:
      </P>
      <Ex name="lists/remove-many" />
      <P><C>remove</C> takes one position. Two of them could mean two things, and the error names both:</P>
      <Ex name="lists/remove-two.fails" />
      <H2>By its value</H2>
      <P><C>remove</C> takes a position, never the item itself:</P>
      <Ex name="lists/remove-value.fails" />
      <P>Find its position first, or keep all the others with <C>filter</C>:</P>
      <Ex name="lists/remove-value" />
      <H2>A position out of range</H2>
      <P>
        It stops the program, as <C>xs[i]</C> does, and the list doesn&apos;t change. For <C>remove_many</C>, one wrong
        position, or the same one twice, is enough, and nothing is taken out. When the compiler can see the mistake, it
        is a compile error.
      </P>
      <Ex name="lists/remove-range.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" line={161} symbol="Taking items out" label="spec 2.2 · remove and insert" />
        <SrcRef file="docs/decisions/0280-list-remove-and-insert.md" label="decision 0280" />
        <SrcRef file="compiler/checker/src/list_edits.rs" line={124} symbol="takes one position" label="the checks" />
        <SrcRef file="runtime/native/src/list_edits.rs" line={96} symbol="fn remove_many" label="in native code" />
        <SrcRef file="tests/conformance/02-types/remove-takes-out-the-item-at-a-position.kav" label="remove, tested" />
        <SrcRef file="tests/conformance/02-types/insert-puts-an-item-before-a-position.kav" label="insert, tested" />
        <SrcRef file="tests/conformance/02-types/remove-many-positions-are-from-before-the-call.kav" label="remove_many, tested" />
        <SrcRef file="tests/conformance/02-types/remove-out-of-range-panics.kav" label="out of range, tested" />
      </div>
      <H2>Two lists together</H2>
      <Ex name="lists/plus" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>evens + [6, 8]</C> is a new list: the items of the first, then those of the second. Neither changes.</li>
        <li><C>log += [&quot;step 1&quot;, &quot;step 2&quot;]</C> adds the items to the end of <C>log</C>, so like <C>push</C> it needs a <C>let</C>. When nothing else holds the list, it grows in place, without copying what it holds.</li>
        <li>Both lists hold the same type.</li>
      </ul>
      <H2>Taking the last item</H2>
      <P>
        <C>pop()</C> takes the last item out and gives it, or <C>none</C> for an empty list. It changes the list, so it
        needs a <C>let</C> too:
      </P>
      <Ex name="lists/pop" />
      <H2>A change nobody would see</H2>
      <P>
        A method that changes a list needs a list that some variable holds. Called on what a function gives, or on a
        slice, the change would be lost at once, so it is refused:
      </P>
      <Ex name="lists/change-lost.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" label="spec 2.2 · lists" />
        <SrcRef file="tests/conformance/02-types/plus-joins-two-lists.kav" label="+, tested" />
        <SrcRef file="tests/conformance/02-types/plus-equals-adds-to-a-list.kav" label="+=, tested" />
        <SrcRef file="tests/conformance/14-standard-library/pop-takes-the-last-item.kav" label="pop, tested" />
        <SrcRef file="tests/conformance/14-standard-library/pop-on-a-const-list-is-an-error.kav" label="pop needs a let, tested" />
        <SrcRef file="tests/conformance/02-types/a-changing-method-needs-a-kept-value.kav" label="a kept value, tested" />
      </div>
    </>
  ),
};

export const sortListDoc: LessonDoc = {
  lead: "sort() gives a sorted copy; sort_by sorts by a key; the slice [::-1] turns a list around.",
  simple: <>Like making a tidy copy of a messy list: <C>sort</C> puts the copy in order, <C>sort_by</C> orders it by something you choose, such as a score, and <C>[::-1]</C> turns it around. The original stays as it was.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="lists/sort" />
      <P>
        Each gives a new list and leaves the original as it was: <C>xs</C> is still <C>[3, 1, 4, 1, 5]</C>.{" "}
        <C>sort_by(.score)</C> sorts players by their score, keeping equal scores in their order.
      </P>
      <Note>
        How text, floats and records sort, sorting by two keys, and which algorithm runs: see{" "}
        <Link href="/docs/collections/sorting/">Sorting</Link>.
      </Note>
    </>
  ),
};

export const pipelineDoc: LessonDoc = {
  lead: "map changes every item, filter keeps some, sum adds them up, fold makes one value your own way, and count, any, all and find ask questions.",
  simple: <>Like a production line: each item passes stations that change it, drop it or count it, and at the end you get one answer. Each station is a word, so the whole line reads like a sentence.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="lists/pipeline" />
      <P>
        Chained, they read like a sentence. They also run as a single loop, with no list built between the steps,
        in <C>kavach run</C> and in native code alike:
      </P>
      <Ex name="functions/dot" />
      <P>
        So a chain over a huge range needs memory for one item, not ten billion. <C>find</C> stops at its answer
        only when nothing can tell: every step in the chain, and <C>find</C>&apos;s own function, only computes and
        can&apos;t fail or panic. Here <C>i % 7</C> can&apos;t fail:
      </P>
      <Ex name="lists/chain-huge-range" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The interpreter joins <C>map</C>, <C>filter</C>, <C>flat_map</C> and <C>enumerate</C> over a list or a range, ending in a step or in <C>sum</C>, <C>count</C>, <C>any</C>, <C>all</C>, <C>find</C>, <C>find_index</C>, <C>find_last_index</C>, <C>for_each</C> or <C>fold</C>.</li>
        <li>Native code (Cranelift and LLVM) joins steps that only compute, over a list or a range written where it is read.</li>
        <li>A step that prints or does other outside work joins only where the output stays in the same order. Otherwise the chain runs as written.</li>
        <li>Not joined yet: slices, a <C>for</C> over a chain, the other ends such as <C>min</C> and <C>max</C>, and loud steps in native code. They run as written, with the same result.</li>
      </ul>
      <H2>What the machine does</H2>
      <P>The same chain, step by step: as written, then fused into one loop.</P>
      <Explainer id="chain" />
      <P>
        Fusing never changes the result: the chain gives what its steps give in turn, over the list as it was when
        the chain ran. A failure or panic is the one the steps in turn would give. See{" "}
        <Link href="/docs/memory/automatic-memory/how-it-stays-fast/">How It Stays Fast</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/06-memory.md" line={130} symbol="Built so far" label="spec 6.1 · what is joined" />
        <SrcRef file="compiler/checker/src/joined_chains.rs" line={34} symbol="pub const STEPS" label="quiet or loud steps" />
        <SrcRef file="compiler/interp/src/joined.rs" line={74} symbol="fn joined_chain" label="in the interpreter" />
        <SrcRef file="compiler/lower/src/lower_lambda.rs" line={25} symbol="LIST_LOOPS" />
        <SrcRef file="compiler/lower/src/lower_lambda/range_loops.rs" line={21} symbol="fn range_loop" label="over a range" />
        <SrcRef file="compiler/passes/src/fuse.rs" line={26} symbol="fuse_loops" />
        <SrcRef file="compiler/backend/llvm/src/branches.rs" line={40} symbol="fn fallback" label="LLVM" />
        <SrcRef file="compiler/backend/cranelift/src/fallback.rs" line={27} symbol="fn fallback" label="Cranelift" />
        <SrcRef file="tests/conformance/06-memory/a-chain-over-a-huge-range-builds-no-list.kav" label="a huge range, tested" />
        <SrcRef file="tests/conformance/06-memory/a-chain-with-one-loud-step-prints-in-order.kav" label="a loud step, tested" />
        <SrcRef file="tests/conformance/06-memory/a-joined-chain-fails-where-the-steps-in-turn-would.kav" label="where it fails, tested" />
      </div>
      <H2>What sum adds</H2>
      <P><C>sum</C> adds numbers: its function gives each item&apos;s number. A function that gives anything else is refused, with what to write:</P>
      <Ex name="lists/sum-text.fails" />
      <P>
        Whole numbers with limits of their own, such as <C>Int&lt;range: 0..=100&gt;</C> or <C>Int8</C>, add up to a
        plain <C>Int</C>. The limits are about each number, not about the total:
      </P>
      <Ex name="lists/sum-limited" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The same holds for a set, a stream, a table and a sum per key.</li>
        <li>A <C>UInt64</C> or a wider type keeps its own type, as an <C>Int</C> may not hold its total. So does a <C>Decimal</C> with fixed places.</li>
        <li><C>min</C> and <C>max</C> give one of the numbers, so they keep its type.</li>
        <li>A total with limits of its own needs a type that fits it: <C>{"Int<range: 0..=300>(marks.sum(m => m))"}</C> for three marks. A conversion into a type the total doesn&apos;t fit stops the program, as <C>{"Int<range: 0..=100>"}</C> would here with 245.</li>
      </ul>
      <SrcRef file="tests/conformance/02-types/a-sum-of-limited-whole-numbers-is-an-int.kav" label="tested" />
      <H2>One value from all the items: fold</H2>
      <P>
        <C>fold(start, f)</C> goes through the items in order and calls <C>f(so_far, item)</C> for each.{" "}
        <C>so_far</C> is <C>start</C> at first, and then what <C>f</C> gave last:
      </P>
      <Ex name="lists/fold" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An empty list gives <C>start</C>.</li>
        <li><C>start</C> and what <C>f</C> gives are of one type.</li>
        <li>For a plain total, write <C>sum</C>, which adds floats exactly.</li>
        <li>When <C>f</C> can fail, its first error ends the <C>fold</C>.</li>
        <li>A range, a set and a <Link href="/docs/collections/streams/">stream</Link> have <C>fold</C> too.</li>
      </ul>
      <P>Other languages call this <C>reduce</C>. The error names Kavach&apos;s form, where <C>start</C> comes first:</P>
      <Ex name="lists/reduce.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/02-built-in-methods.md" label="spec 14.2 · lists" />
        <SrcRef file="tests/conformance/14-standard-library/fold-goes-through-the-items-in-order.kav" label="fold, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fold-needs-a-start-of-its-results-type.kav" label="its start, tested" />
      </div>
      <H2>The first items, and the rest</H2>
      <P>
        <C>scores[:2]</C> is the first two items, and <C>scores[2:]</C> all but them: a <em>slice</em>, written in
        brackets. Asking for more than the list holds gives what there is. Slices, steps and <C>#</C> for counting from
        the end are in <Link href="/docs/collections/indexing-and-slicing/">Indexing and Slicing</Link>.
      </P>
      <H2>Where an item is, and doing something with each</H2>
      <P>
        <C>find_index(test)</C> gives the position of the first item that passes, and <C>find_last_index(test)</C>{" "}
        that of the last, or <C>none</C>. <C>for_each(f)</C> calls <C>f</C> on every item, in order, for what it does,
        and gives nothing:
      </P>
      <Ex name="lists/find-index" />
      <SrcRef file="tests/conformance/14-standard-library/lists-and-sets-walk-with-for-each-and-find-index.kav" label="tested" />
      <H2>One name for each job</H2>
      <P>
        Each job has one method. A name another language uses for the same job is a compile error that names
        Kavach&apos;s: <C>some</C> names <C>any</C>, <C>every</C> names <C>all</C>, <C>includes</C> names{" "}
        <C>contains</C>, <C>each</C> and <C>forEach</C> name <C>for_each</C>, and <C>find_first_index</C> names{" "}
        <C>find_index</C>, as <C>index_of</C> finds the first <C>x</C>:
      </P>
      <Ex name="lists/some.fails" />
      <P>Method names are <C>snake_case</C>, like every name of a value, so a camelCase name says which one to write:</P>
      <Ex name="lists/find-index-camel.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/02-built-in-methods.md" label="spec 14.2 · one name per job" />
        <SrcRef file="tests/conformance/14-standard-library/other-languages-method-names-say-kavachs.kav" label="some, tested" />
        <SrcRef file="tests/conformance/14-standard-library/camel-case-method-names-name-snake-case.kav" label="camelCase, tested" />
      </div>
    </>
  ),
};
