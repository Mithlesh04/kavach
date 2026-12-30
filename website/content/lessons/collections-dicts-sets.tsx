import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { HopDiagram } from "@/components/hop-diagram";
import { C } from "@/components/inline-code";
import { RaceChart } from "@/components/race-chart";
import { SrcRef } from "@/components/src-ref";
import { VerifyBlock } from "@/components/verify-block";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Dicts ----------

export const mapsDoc: LessonDoc = {
  lead: "A dict stores values under keys: {\"anna\": 31} keeps 31 under the key \"anna\".",
  simple: <>A dict, short for dictionary, is like a row of labelled lockers: each label, the key, opens one locker with a value inside. You find things by their label, not by their position.</>,
  minutes: 5,
  before: ["collections/lists", "basics/if-let"],
  body: (
    <>
      <Ex name="maps/ages" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>{"{String: Int}"}</C> is a dict from text keys to whole-number values, the type <C>{"Dict<String, Int>"}</C>; <C>{"{:}"}</C> is an empty one.</li>
        <li>Reading a key gives an optional: the key may not be there, so <C>?? 0</C> says what to use then.</li>
        <li>A loop visits the entries in the order they were added, every time.</li>
      </ul>
      <H2>Keys</H2>
      <P>
        A key written as a plain name is that text, as in JavaScript: <C>{"{name: \"Anna\"}"}</C> has the key{" "}
        <C>&quot;name&quot;</C>. For the value of a variable, put it in brackets. Other keys are literals, such as
        text in quotes, numbers, <C>true</C> and <C>false</C>, or tuples, <C>{"{(x, 1): \"a\"}"}</C>:
      </P>
      <Ex name="maps/keys" />
      <P>
        A key worked out by code, such as a call or a sum, goes in brackets too: <C>{"{[key_for(7)]: \"Anna\"}"}</C>.
        Without them the braces read as a block, and the error says to add them:
      </P>
      <Ex name="maps/key-code.fails" />
      <P>
        <C>{"{}"}</C> is an empty block, not a dict, so an empty dict is <C>{"{:}"}</C>. Brackets, as Swift writes a
        dict, are refused with the fix:
      </P>
      <Ex name="maps/brackets.fails" />
      <P>
        A dict holds one type of value. For functions of different types, see{" "}
        <Link href="/docs/functions/functions-as-values/">Functions as Values</Link>.
      </P>
      <Note>Other languages call this a map, a dictionary, a hash map or an object. A value can be a list, a dict or a set too: see <Link href="/docs/collections/nested-and-mixed-collections/">Nested and Mixed Collections</Link>.</Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" label="spec 2.2 · collections" />
        <SrcRef file="docs/decisions/0129-maps-written-with-braces.md" label="decision 0129 · braces" />
        <SrcRef file="docs/decisions/0130-map-renamed-dict.md" label="decision 0130 · Dict" />
      </div>
    </>
  ),
  tryIt: {
    task: <>Count how many times each word appears in <C>[&quot;a&quot;, &quot;b&quot;, &quot;a&quot;]</C>.</>,
    answer: (
      <P>
        Start with <C>{"let counts: {String: Int} = {:}"}</C>; for each word, <C>counts[w] = (counts[w] ?? 0) + 1</C>.
        It ends as <C>{"{\"a\": 2, \"b\": 1}"}</C>.
      </P>
    ),
  },
  deeper: (
    <>
      <P>
        Past the caches, each hop into memory costs about 70 ns whatever you compute there. The design question
        is not the hash, it is <strong className="text-ink">how many hops one lookup touches</strong>:
      </P>
      <HopDiagram />
      <P>
        Kavach keeps keys and values side by side in one flat table and probes it linearly at most half full, so
        a lookup is about 1.5 probes, each a quarter of a cache line. The hash is seeded for every run, so hostile
        keys can&apos;t force collisions.
      </P>
      <P>
        C++&apos;s <C>std::unordered_map</C> promises that erasing never moves other entries, which forces one
        heap node per entry: one more hop. Kavach promised insertion order and no aliasing instead. Check both:
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/table.rs" line={213} symbol="bucket_of" />
        <SrcRef
          file="libstdc%2B%2B-v3/include/bits/hashtable.h"
          symbol="_M_find_before_node"
          repo={{ url: "https://github.com/gcc-mirror/gcc/blob/master", label: "gcc-13" }}
        />
      </div>
      <RaceChart suite="lookups" id="dict" />
      <VerifyBlock suite="lookups" id="dict" />
    </>
  ),
};

export const makeMapDoc: LessonDoc = {
  lead: "Write key: value pairs in braces, or start empty with {:} and a type.",
  simple: <>Write the labels and their values out in full, or start with an empty dict and fill it later. An empty dict must say what kind of labels and values it will hold.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="maps/sub-create" />
      <P>
        A key written twice in one literal keeps the last value, in the place of the first. <C>keys()</C> and{" "}
        <C>values()</C> give lists, in the order the keys were first added:
      </P>
      <Ex name="maps/duplicate-key" />
      <H2>From two dicts: merge</H2>
      <P>
        <C>a.merge(b)</C> gives a new dict with the keys of both. Where both have a key, <C>b</C>&apos;s value is
        kept, so settings a person gave go over the defaults:
      </P>
      <Ex name="maps/merge" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>a</C>&apos;s keys come first, in their order, then those only <C>b</C> has.</li>
        <li><C>a</C> and <C>b</C> stay as they were. To change a dict in a <C>let</C>, write <C>a = a.merge(b)</C>; Python&apos;s <C>update</C> is an error that says so.</li>
        <li>The new dict has no limit, whatever limits <C>a</C> and <C>b</C> have.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/02-built-in-methods.md" label="spec 14.2 · dicts" />
        <SrcRef file="tests/conformance/14-standard-library/dict-merge-keeps-the-others-values.kav" label="merge, tested" />
      </div>
      <H2>With a limit</H2>
      <P>
        When a dict should never hold more than <C>n</C> entries, say so in its type: <C>{"{String: Int}<max: 100>"}</C>{" "}
        makes room for all of them at once. See <Link href="/docs/collections/collections-with-a-limit/">Collections with a Limit</Link>.
      </P>
    </>
  ),
};

export const readMapDoc: LessonDoc = {
  lead: "dict[key] gives an optional: the value, or none when the key isn't there.",
  simple: <>Like asking at a cloakroom for a coat by its ticket number: you may get the coat, or be told there is none for that ticket. So you also say what to use when nothing is there.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="maps/sub-read" />
      <P>
        Because a read is an optional, a method that only reads, such as <C>len</C>, can&apos;t be called on it
        straight away. The error says what to write instead:
      </P>
      <Ex name="maps/entry-len.fails" />
      <P>
        <C>groups[&quot;small&quot;]?.len()</C> gives the length, or <C>none</C> when the key is missing;{" "}
        <C>(groups[&quot;small&quot;] ?? []).len()</C> counts a missing key as an empty list.
      </P>
      <P>To ask only whether a key is there, <C>contains_key</C> says it by name:</P>
      <Ex name="collections/contains-key" />
      <SrcRef file="tests/conformance/02-types/reading-a-dict-entry-gives-an-optional.kav" label="tested" />
      <H2>What the machine does</H2>
      <P>
        A dict keeps its entries in the order they were added, each with its key&apos;s hash. Step through a lookup in
        a small dict, then in one big enough to have an index:
      </P>
      <Explainer id="dict-lookup" />
      <P>
        When you know how many entries are coming, <C>Dict.capacity(n)</C> makes room for them in one go: room for
        the entries at once, and an index of the size they need when the dict first builds one. It also makes{" "}
        <C>n</C> the most the dict may hold (<Link href="/docs/collections/collections-with-a-limit/">Collections with a Limit</Link>).
        The room made ahead stops at 2^26 entries, so a hostile number can&apos;t ask for all the memory at once.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/table.rs" line={164} symbol="pub fn find" />
        <SrcRef file="runtime/native/src/rt_maps.rs" line={132} symbol="text_hash" />
        <SrcRef file="runtime/native/src/hashing.rs" line={13} symbol="fn seed" />
        <SrcRef file="runtime/native/src/table.rs" line={136} symbol="with_room" />
      </div>
    </>
  ),
};

export const changeMapDoc: LessonDoc = {
  lead: "dict[key] = value adds a key or changes its value; remove(key) takes it out.",
  simple: <>Like a notice board with name tags: pin a note under a new name, swap the note under a name that is already there, or take a name and its note down.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="maps/sub-change" />
      <P>Removing a key that isn&apos;t there changes nothing, and is no error. A set&apos;s <C>remove</C> is the same.</P>
      <H2>Changing the value under a key</H2>
      <P>
        When the value is a list or a set, <C>push</C>, <C>insert</C>, <C>pop</C>, <C>add</C> and <C>remove</C> change it where it
        is, inside the dict. <C>groups[&quot;small&quot;].push(3)</C> means the same as{" "}
        <C>groups[&quot;small&quot;] += [3]</C>:
      </P>
      <Ex name="maps/entry-push" />
      <P>Every operator with <C>=</C> works on an entry, for any type that has the operator:</P>
      <Ex name="operators/dict-entry-op" />
      <P>A key that isn&apos;t there stops the program and names the key, as an index past the end of a list does:</P>
      <Ex name="maps/entry-missing.panics" />
      <P>
        The dict holds its own copy. Changing the list inside it leaves the variable it came from alone (see{" "}
        <Link href="/docs/memory/values-not-references/coming-from-javascript-and-python/">coming from JavaScript and Python</Link>).
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" label="spec 2.2 · changing methods" />
        <SrcRef file="tests/conformance/02-types/a-changing-method-on-a-dict-entry-changes-it.kav" label="changes it, tested" />
        <SrcRef file="tests/conformance/02-types/removing-what-isnt-there-does-nothing.kav" label="removing nothing, tested" />
        <SrcRef file="tests/conformance/02-types/a-changing-method-on-a-missing-dict-key-panics.kav" label="missing key, tested" />
        <SrcRef file="tests/conformance/02-types/adding-into-a-missing-dict-key-panics.kav" label="+= on a missing key, tested" />
      </div>
    </>
  ),
};

export const walkMapDoc: LessonDoc = {
  lead: "Loop over (key, value) pairs, or over keys() or values() alone.",
  simple: <>Going through a dict is like reading a notebook of names and numbers from the first page to the last, in the order they were written: take each name with its number, or only the names, or only the numbers.</>,
  minutes: 2,
  body: <Ex name="maps/sub-walk" />,
};

// ---------- Sets ----------

export const setsDoc: LessonDoc = {
  lead: "A set holds each value once. Adding a value it already has changes nothing.",
  simple: <>A set is like a guest book where each person signs only once: however often someone visits, their name appears one time. It quickly answers &quot;have I seen this before?&quot;</>,
  minutes: 3,
  before: ["collections/lists"],
  body: (
    <>
      <Ex name="sets/sub-dedupe" />
      <P>
        Five visits, three people: the set kept each name once, in the order first seen. Use a set to remove
        duplicates, or to ask quickly whether you have seen something.
      </P>
    </>
  ),
};

export const makeSetDoc: LessonDoc = {
  lead: "Set.of(…) makes a set; add and remove change it, so it must be a let.",
  simple: <>Make a set from a few values, then add or cross out values later, like names on a guest list. Because it changes, it must be a <C>let</C>.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="sets/sub-build" />
      <P>A set isn&apos;t made by calling its type like a function, as in some other languages. The message says what to write instead:</P>
      <Ex name="sets/sub-call.fails" />
    </>
  ),
};

export const checkSetDoc: LessonDoc = {
  lead: "contains asks whether a value is in the set; a loop visits the values in insertion order.",
  simple: <>Like checking the guest list at the door: is this name on it, yes or no? You can also read the whole list, in the order the names were added.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="sets/sub-walk" />
      <H2>Asking about every value</H2>
      <P>
        A set has the list methods that ask about every value: <C>any</C>, <C>all</C>, <C>count</C>, <C>sum</C>,{" "}
        <C>fold</C>, <C>find</C> and <C>for_each</C>, over its values in insertion order. <C>map</C> and <C>filter</C> give a new
        set, so equal results are kept once:
      </P>
      <Ex name="sets/methods" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/02-collections.md" label="spec 2.2 · sets" />
        <SrcRef file="tests/conformance/14-standard-library/sets-walk-like-lists.kav" label="any, all, sum, find, tested" />
        <SrcRef file="tests/conformance/14-standard-library/set-map-and-filter-give-sets.kav" label="map and filter, tested" />
      </div>
    </>
  ),
};

export const combineSetsDoc: LessonDoc = {
  lead: "union gives the values in either of two sets, intersection those in both, and difference those in the first only.",
  simple: <>Take two guest lists. Who came on either day? Who came on both? Who came on Monday but not on Tuesday? Each question makes a new list from the two, and the two stay as they were.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="sets/combine" />
      <Table
        header={["Method", "Gives", "Example", "Result"]}
        rows={[
          ["`a.union(b)`", "The values in `a`, in `b` or in both", "`Set.of(1, 2).union(Set.of(2, 3))`", "`Set.of(1, 2, 3)`"],
          ["`a.intersection(b)`", "The values in both", "`Set.of(1, 2).intersection(Set.of(2, 3))`", "`Set.of(2)`"],
          ["`a.difference(b)`", "The values of `a` that aren't in `b`", "`Set.of(1, 2).difference(Set.of(2, 3))`", "`Set.of(1)`"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The values come in <C>a</C>&apos;s order. <C>union</C> then adds those only <C>b</C> has, in <C>b</C>&apos;s order.</li>
        <li>Each gives a new set. <C>a</C> and <C>b</C> don&apos;t change.</li>
        <li>The new set has no limit, even when <C>a</C> was made with <Link href="/docs/collections/collections-with-a-limit/">a limit</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/02-built-in-methods.md" label="spec 14.2 · sets" />
        <SrcRef file="tests/conformance/14-standard-library/set-union-intersection-and-difference.kav" label="tested" />
      </div>
    </>
  ),
};

// ---------- Tuples ----------

export const tuplesDoc: LessonDoc = {
  lead: "A tuple groups a few values, of any types, in brackets: (200, \"OK\").",
  simple: <>A tuple is like a small envelope holding a few things that belong together, of any kinds, such as a code number and a short message. It is handy when a function must give back two things at once.</>,
  minutes: 3,
  before: ["functions/functions"],
  body: (
    <>
      <Ex name="types/tuples" />
      <P>
        Read one value by its place, counted from 0: <C>pair.0</C> is the first. In a <C>let</C>,{" "}
        <C>pair.0 = 404</C> sets it.
      </P>
      <P>A tuple is handy for giving back two values from a function. Take it apart into names in one line:</P>
      <Ex name="types/tuple-parts" />
      <P>
        A tuple has two items or more, with no upper limit. There is no tuple of one item: <C>(5)</C> is just{" "}
        <C>5</C> in brackets, and <C>()</C> is nothing:
      </P>
      <Ex name="types/tuple-sizes" />
      <P><C>(5,)</C>, Python&apos;s tuple of one item, is a compile error that says to write the value alone:</P>
      <Ex name="types/tuple-one.fails" />
      <SrcRef file="docs/spec/02-types/03-tuples.md" line={8} symbol="is a compile error" label="spec 2.3 · no tuple of one item" />
      <Note>
        Use tuples for short-lived groupings. When the same group is passed around, give its parts names with a{" "}
        <Link href="/docs/types/records/">record</Link>.
      </Note>
    </>
  ),
};
