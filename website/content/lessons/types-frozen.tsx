import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Frozen Values ----------
//
// Spec 2.20 (decision 0141): `x.freeze()` gives a `Frozen<T>` that never
// changes, even in a `let`; `unfreeze()` gives a copy that can.

const SPEC = "docs/spec/02-types/20-frozen-values.md";
const TESTS = "tests/conformance/02-types";

export const frozenDoc: LessonDoc = {
  lead: "x.freeze() gives a Frozen<T>: a value whose fields and items never change, even in a let, all the way down. unfreeze() gives a copy that can change.",
  simple: <>Freezing a value is like laminating a printed page: you can still read every word, but nobody can write on it. To change it, you make a fresh copy.</>,
  minutes: 7,
  before: ["basics/variables", "types/records", "memory/values-not-references"],
  body: (
    <>
      <Ex name="frozen/basics" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>freeze</C> and <C>unfreeze</C> are methods every value has: lists, dicts, records, and types a library didn&apos;t design. They need no <C>use</C>.</li>
        <li>
          Values are already copies (<Link href="/docs/memory/values-not-references/">values, not references</Link>), so no
          other code changes what a variable holds. Freezing adds that the code holding the value can&apos;t change it
          either, so a library can hand out a value and know it stays as it was made.
        </li>
        <li>
          For one field of a type the library declares, <C>pub(read)</C> does the same:{" "}
          <Link href="/docs/tools/modules/pub/">fields others only read</Link>.
        </li>
      </ul>
      <H2>Reading and changing</H2>
      <P>
        Reading works as on a <C>T</C>: fields, items, the methods that don&apos;t change it, <C>for</C>,{" "}
        <C>print</C>, comparisons and <C>==</C>. Every change is a compile error that says to call{" "}
        <C>unfreeze()</C>, even in a <C>let</C>:
      </P>
      <Ex name="frozen/item.fails" />
      <Ex name="frozen/change.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Refused the same way: <C>+=</C> and the other <C>op=</C>, and passing the value, or a part of it, to an <C>inout</C> parameter.</li>
        <li>A part read out, such as <C>order.lines</C>, is a copy of the part, and frozen too: see <a href="#parts-stay-frozen">Parts stay frozen</a>.</li>
        <li>A frozen value prints, turns into text and encodes to JSON as its <C>T</C>, with nothing to say it is frozen: <C>limits</C> above prints as a plain dict.</li>
      </ul>
      <P>
        A <C>let</C> holding a frozen value may be given another frozen value of its type: the variable is still a
        variable. <C>with</C> makes a new value, and it isn&apos;t frozen:
      </P>
      <Ex name="frozen/let-again" />
      <P>
        A plain value goes where a <C>Frozen&lt;T&gt;</C> is written, as a copy: in a variable, or given to a
        parameter. Changing the plain value later doesn&apos;t change the frozen one:
      </P>
      <Ex name="frozen/plain" />
      <P>Freezing a frozen value, and unfreezing a plain one, are compile errors too:</P>
      <Ex name="frozen/twice.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-frozen-value-reads-as-its-type.kav`} label="reading, tested" />
        <SrcRef file={`${TESTS}/a-frozen-list-cant-change-in-place.kav`} label="no change in place, tested" />
        <SrcRef file={`${TESTS}/a-frozen-let-may-hold-another-frozen-value.kav`} label="a let, tested" />
        <SrcRef file={`${TESTS}/with-on-a-frozen-record-gives-a-plain-value.kav`} label="with, tested" />
        <SrcRef file={`${TESTS}/unfreeze-gives-a-copy-that-can-change.kav`} label="unfreeze, tested" />
        <SrcRef file={`${TESTS}/a-frozen-value-prints-as-its-value.kav`} label="printing, tested" />
        <SrcRef file={`${TESTS}/a-plain-value-goes-into-a-frozen-one-as-a-copy.kav`} label="a plain value, tested" />
      </div>
      <H2>Nested values</H2>
      <P><C>freeze()</C> freezes the whole value, every list, dict and record inside it:</P>
      <Ex name="frozen/deep.fails" />
      <P>
        <C>freeze(nested: false)</C> freezes only the top level. Its own fields and items can&apos;t be assigned, and
        nothing is added or taken away, but the values inside may still change in place:
      </P>
      <Ex name="frozen/nested" />
      <Ex name="frozen/top-level.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>nested:</C> is written <C>true</C> or <C>false</C>, as it is part of the value&apos;s type.</li>
        <li>A <C>Frozen&lt;T&gt;</C> written in a signature is frozen all the way down; one frozen only at its top level fits there too.</li>
        <li><C>unfreeze()</C> gives a copy that can change all the way down.</li>
      </ul>
      <H2>Parts stay frozen</H2>
      <P>
        A part read out of a value frozen all the way down is frozen too: a field, an item, a slice, a{" "}
        <C>for</C> loop&apos;s item, and a name a pattern takes it apart into. So changing it is a compile error:
      </P>
      <Ex name="frozen/parts.fails" />
      <P>
        A part that can&apos;t change in place anyway, such as a number, text or a <C>Bool</C>, keeps its plain type.
        For a part that can change, <C>unfreeze()</C> gives a copy of just that part:
      </P>
      <Ex name="frozen/parts" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A part of a sealed value is frozen without the key, so <C>unfreeze()</C> opens it.</li>
        <li>The parts of a value frozen with <C>nested: false</C> are plain, as they may change.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/freeze-is-deep-by-default.kav`} label="deep, tested" />
        <SrcRef file={`${TESTS}/nested-false-freezes-only-the-top-level.kav`} label="nested: false, tested" />
        <SrcRef file={`${TESTS}/parts-of-a-frozen-value-stay-frozen.kav`} label="parts stay frozen, tested" />
        <SrcRef file={`${TESTS}/parts-of-a-frozen-value-read-as-their-type.kav`} label="plain parts, tested" />
      </div>
      <P>
        The same holds for what a method hands out. <C>xs.first()</C>, <C>xs.last()</C>, <C>xs.get(i)</C>,{" "}
        <C>xs.find(…)</C>, <C>xs.min()</C> and <C>xs.max()</C> give a <C>Frozen&lt;T&gt;?</C>, and <C>m.get(k)</C>{" "}
        a <C>Frozen&lt;V&gt;?</C>. <C>m.values()</C>, <C>m.keys()</C>, <C>xs.filter(…)</C>, <C>xs.sort()</C> and{" "}
        <C>xs.enumerate()</C> give a frozen list. Changing one is a compile error:
      </P>
      <Ex name="frozen/method-parts.fails" />
      <P>
        One rule covers it all: what a method takes out of a frozen value stays frozen, and <C>unfreeze()</C> gives
        a copy that can change:
      </P>
      <Ex name="frozen/method-parts" />
      <P>
        A result the call <em>makes</em>, rather than takes out, is plain: a count, a <C>Bool</C>, and a new
        collection, such as the dict <C>map_values</C> gives. But the items of the frozen value inside such a
        collection stay frozen. <C>orders.group_by(f)</C> is a plain dict of plain lists, so you may add keys and
        items, and each order in it is still a <C>Frozen&lt;Order&gt;</C>:
      </P>
      <Ex name="frozen/made-results" />
      <Ex name="frozen/made-results.fails" />
      <P>
        A method that puts two collections together follows the one it is called on: <C>union</C>,{" "}
        <C>intersection</C> and <C>difference</C> of a set, and <C>merge</C> of a dict. Called on a plain value it
        gives a plain one, whatever the other is:
      </P>
      <Ex name="frozen/join" />
      <P>Called on a frozen value it gives a frozen one:</P>
      <Ex name="frozen/join.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={75} symbol="The same holds for what a method gives" label="spec 2.20 · what a method gives" />
        <SrcRef file="compiler/checker/src/frozen_parts.rs" line={43} symbol="fn method_part" label="which results stay frozen" />
        <SrcRef file="compiler/checker/src/catalog.rs" line={54} symbol="fn gives_items" label="a method that gives items" />
        <SrcRef file={`${TESTS}/items-a-method-gives-stay-frozen.kav`} label="method items stay frozen, tested" />
        <SrcRef file={`${TESTS}/a-result-a-method-makes-is-plain.kav`} label="made results are plain, tested" />
        <SrcRef file={`${TESTS}/joining-sets-and-dicts-follows-the-one-called-on.kav`} label="two together, tested" />
      </div>
      <H2>Functions given to a method</H2>
      <P>
        A function given to a method of a frozen value gets each item frozen too. That holds for <C>map</C>,{" "}
        <C>filter</C>, <C>sort_by</C> and every other method that hands the items to a function, including one you
        add with <Link href="/docs/types/extend/">extend&lt;T&gt; [T]</Link>. In <C>orders.map(o =&gt; …)</C>, the
        parameter <C>o</C> is a <C>Frozen&lt;Order&gt;</C>, so nothing taken out of it can change:
      </P>
      <Ex name="frozen/given.fails" />
      <P>
        The list <C>map</C> gives is made by the function, so its type is what the function gives back. A part that
        can&apos;t change in place, such as an <C>Int</C>, is plain. <C>o</C> itself stays frozen, and{" "}
        <C>o.unfreeze()</C> gives a copy that can change:
      </P>
      <Ex name="frozen/given" />
      <Table
        header={["Call", "Gives", "Can it change?"]}
        rows={[
          ["`orders.map(o => o.id)`", "`[Int]`", "Yes: `ids.push(9)` above"],
          ["`orders.map(o => o)`", "`[Frozen<Order>]`", "The list can; each order can't"],
          ["`orders.map(o => o.unfreeze())`", "`[Order]`", "Yes, all the way down"],
        ]}
      />
      <P>
        A function whose parameter is written as a plain type, a lambda <C>(o: Order) =&gt; …</C> or a named
        function such as <C>total</C>, still takes the frozen items when it only reads that parameter, as any
        function does (see <a href="#passing-a-frozen-value">Passing a frozen value</a>):
      </P>
      <Ex name="frozen/given-plain" />
      <P>
        One that keeps the item or gives it back is a compile error. Write <C>Frozen&lt;Order&gt;</C> for the
        parameter, or call the method on <C>orders.unfreeze()</C>. A lambda written <C>(o: Order) =&gt; o</C> is
        refused the same way:
      </P>
      <Ex name="frozen/given-plain.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={87} symbol="A function given to such a method" label="spec 2.20 · functions given the items" />
        <SrcRef file="compiler/checker/src/frozen_fn_args.rs" line={44} symbol="fn note_fns_given_items" label="the check" />
        <SrcRef file={`${TESTS}/a-function-given-frozen-items-gets-them-frozen.kav`} label="items stay frozen, tested" />
        <SrcRef file={`${TESTS}/items-given-to-a-function-read-as-their-type.kav`} label="what map gives, tested" />
        <SrcRef file={`${TESTS}/a-plain-parameter-that-only-reads-takes-frozen-items.kav`} label="a plain parameter that reads, tested" />
        <SrcRef file={`${TESTS}/a-plain-parameter-must-only-read-a-frozen-item.kav`} label="one that keeps it, tested" />
      </div>
      <H2>Passing a frozen value</H2>
      <P>
        A <C>Frozen&lt;T&gt;</C> goes where a <C>T</C> is written only as an argument, and only to a function that{" "}
        <strong>only reads</strong> that parameter. The compiler works that out from the body, so reading functions
        stay plain and still take frozen values:
      </P>
      <Ex name="frozen/passing" />
      <P>
        A function only reads a parameter when every use of it reads from it: <C>.field</C>, <C>[i]</C>, a method
        that doesn&apos;t change it, <C>for</C>, an operator, text, <C>print</C>, or passing it on to another function
        that only reads. Keeping it in a <C>let</C>, a record or a list, or giving it back, is not only reading:
      </P>
      <Ex name="frozen/keep.fails" />
      <P>
        A part of the parameter that could change in place counts as the parameter: a field such as{" "}
        <C>o.lines</C>, an item, a slice, or what a method gives out of it. So giving back <C>o.lines</C> is not
        only reading either, while a part that can&apos;t change in place, such as <C>o.id</C>, may go anywhere:
      </P>
      <Ex name="frozen/part-back.fails" />
      <P>
        Where a type is worked out, as in <C>let copy = order</C> or a generic function given a frozen value, the
        type worked out is the frozen one, so nothing is lost:
      </P>
      <Ex name="frozen/worked-out.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-frozen-value-goes-to-a-function-that-only-reads.kav`} label="only reads, tested" />
        <SrcRef file={`${TESTS}/a-function-that-keeps-a-parameter-refuses-a-frozen-value.kav`} label="keeps it, tested" />
        <SrcRef file={`${TESTS}/a-function-that-gives-back-a-part-refuses-a-frozen-value.kav`} label="gives back a part, tested" />
        <SrcRef file={`${TESTS}/a-frozen-value-is-not-a-plain-value-elsewhere.kav`} label="elsewhere, tested" />
      </div>
      <P>
        A library can also seal a frozen value with a key, so only the library unfreezes it:{" "}
        <Link href="/docs/types/frozen-values/sealed-with-a-key/">Sealed with a key</Link>. Coming from JavaScript?{" "}
        <Link href="/docs/start/coming-from-another-language/javascript/">Object.freeze compared</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 2.20 · frozen values" />
        <SrcRef file="docs/decisions/0141-freeze.md" label="decision 0141" />
        <SrcRef file="compiler/checker/src/collect.rs" line={339} symbol="Frozen" />
      </div>
    </>
  ),
};

export const frozenKeyDoc: LessonDoc = {
  lead: "x.freeze(key: k) seals a value: only unfreeze(key: k), with an equal key, opens it. A library makes the key a type of its own, so only the library unfreezes what it froze.",
  simple: <>A sealed value is like a locked display case: everyone can look inside, but only the shop that has the key can open it.</>,
  minutes: 5,
  before: ["types/frozen-values", "tools/modules/pub"],
  body: (
    <>
      <P>
        Here <C>session</C> hands out sessions that other modules read but never change. <C>SessionKey</C> has no{" "}
        <C>pub</C>, so no other module can name it, and only <C>session</C> can unfreeze a session:
      </P>
      <Files name="frozen/key" first={["src/session.kav", "src/main.kav"]} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The key&apos;s type is part of the frozen value&apos;s type, written second: <C>Frozen&lt;Session, SessionKey&gt;</C>.</li>
        <li>A type that is <C>pub</C> but has a private field can&apos;t be made outside its module either, so it seals too.</li>
        <li>A sealed value carries its key while the program runs. A value frozen without a key is the plain value, and freezing and unfreezing it costs nothing.</li>
      </ul>
      <P>
        The key never shows. A sealed value prints, turns into text, compares, hashes and encodes to JSON as its{" "}
        <C>T</C>, everywhere: in generic code, inside a list, a record or a dict, and in JSON. Only{" "}
        <C>unfreeze(key: …)</C> reads the key:
      </P>
      <Ex name="frozen/key-never-shows" />
      <H2>A wrong key</H2>
      <P>
        <strong>While compiling, by its type.</strong> When the key&apos;s type is private to its module, code in any
        other module that calls <C>unfreeze(key: …)</C> is a compile error that names the module, even with a key of
        that type:
      </P>
      <Files name="frozen/key-elsewhere.fails" first={["src/main.kav", "src/session.kav"]} outcome="refused" />
      <P><C>unfreeze()</C> without a key on a sealed value is a compile error too:</P>
      <Ex name="frozen/no-key.fails" />
      <P>
        <strong>While running, by its value.</strong> A key of the right type that isn&apos;t equal (<C>==</C>) to
        the one the value was sealed with is an <Link href="/docs/errors/kinds-of-errors/">error</Link> the program handles. So{" "}
        <C>unfreeze(key: …)</C> can fail with an <C>Error</C>, and is written with <C>try</C>, <C>catch</C> or{" "}
        <C>match</C>, as <C>promote</C> above does:
      </P>
      <Ex name="frozen/wrong-key" />
      <P>
        Only <C>.freeze(key: k)</C> makes a sealed value, as only it gives the value its key. So a plain value
        doesn&apos;t go where a sealed <C>Frozen&lt;T, K&gt;</C> is written:
      </P>
      <Ex name="frozen/plain-sealed.fails" />
      <H2>Matching a sealed value</H2>
      <P>
        A <C>match</C> reads a sealed value&apos;s parts in its arms, or names the whole value in every arm, which
        keeps it sealed. Both in one <C>match</C> is a compile error, as the name would hold the value without its key:
      </P>
      <Ex name="frozen/match" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-key-seals-a-frozen-value.kav`} label="a key, tested" />
        <SrcRef file={`${TESTS}/a-private-key-seals-for-other-modules/src/main.kav`} label="other modules, tested" />
        <SrcRef file={`${TESTS}/a-sealed-value-needs-its-key.kav`} label="needs its key, tested" />
        <SrcRef file={`${TESTS}/a-wrong-key-is-an-error.kav`} label="a wrong key, tested" />
        <SrcRef file="compiler/checker/src/frozen.rs" line={29} symbol="WRONG_KEY" label="the wrong key's error" />
        <SrcRef file={`${TESTS}/a-plain-value-is-not-a-sealed-one.kav`} label="only freeze(key:) seals, tested" />
        <SrcRef file={`${TESTS}/a-match-reads-a-frozen-union.kav`} label="match, tested" />
        <SrcRef file={SPEC} label="spec 2.20 · sealed with a key" />
        <SrcRef file="docs/decisions/0169-sealed-values-as-a-record.md" label="decision 0169 · the key never shows" />
        <SrcRef file={`${TESTS}/a-sealed-value-prints-as-its-value-in-generic-code.kav`} label="generic code, tested" />
        <SrcRef file={`${TESTS}/a-sealed-value-inside-other-values-prints-as-its-value.kav`} label="inside other values, tested" />
        <SrcRef file={`${TESTS}/a-sealed-value-compares-as-its-value.kav`} label="==, tested" />
        <SrcRef file={`${TESTS}/a-sealed-value-hashes-as-its-value.kav`} label="hashing, tested" />
        <SrcRef file={`${TESTS}/a-sealed-value-encodes-to-json-as-its-value.kav`} label="JSON, tested" />
      </div>
    </>
  ),
};
