import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- Random Numbers › Keys ----------
//
// Spec 14.15's "Keys" (decision 0181): random.key, split, fold, uniform,
// normal, categorical and shuffle, written in Kavach in
// stdlib/random/random.kav, and keys in a gpu fn.

const SPEC = "docs/spec/14-standard-library/15-random.md";
const SRC = "stdlib/random/random.kav";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** Spec 14.15's table of keyed calls. */
const KEYS = (() => {
  const t = specTables("14-standard-library/15-random.md", "14.15").find((x) => x.heading === "Keys");
  if (!t) throw new Error("spec 14.15: no table under Keys");
  return t;
})();

export const randomKeysDoc: LessonDoc = {
  lead: "A random.Key gives random numbers worked out from the key alone, so they are the same in every task, on every core and every machine, with no uses Random.",
  simple: <>A key is like the number printed on a lottery ticket. Anyone holding the same ticket gets the same draw, wherever and whenever they open it. Give each worker its own ticket, and no worker&apos;s draw depends on who went first.</>,
  minutes: 4,
  before: ["standard-library/random-numbers"],
  body: (
    <>
      <P>
        Numbers from <Link href="/docs/standard-library/random-numbers/">random.seeded</Link> repeat in one task. Tasks
        on many cores take turns in a different order on each run, so a seed can&apos;t make their numbers repeat. A key
        can: <C>random.key(seed)</C> makes one, and <C>split</C> gives each task its own.
      </P>
      <Ex name="random/keys" />
      <ul className={list}>
        <li><C>random.Key</C> is a record of two <C>UInt32</C>s, <C>high</C> and <C>low</C>: the seed&apos;s top 32 bits and its bottom 32. It prints, compares and passes to a task like any value.</li>
        <li>Keyed calls need no <C>uses Random</C>. The same key gives the same result on every run, every machine and in both engines; under <C>kavach test</C>, the <C>Random</C> fake doesn&apos;t change them.</li>
        <li><C>shuffle</C> is <C>random.shuffle</C>&apos;s shuffle, each place drawn from the key. <C>categorical(weights)</C> gives an index, each as likely as its weight; a weight of 0 is never chosen.</li>
      </ul>
      <H2>One key, one draw</H2>
      <P>
        Every draw starts at the beginning of its key&apos;s numbers, so two draws from one key give the same number.
        Split or fold the key for each draw:
      </P>
      <Ex name="random/split-fold" />
      <ul className={list}>
        <li><C>key.split(n)</C> gives <C>n</C> new keys, for tasks. <C>key.fold(i)</C> gives the key for the number <C>i</C>: a step, a layer, an item.</li>
        <li>The new keys&apos; numbers are unrelated to their parent&apos;s, and <C>key.split(n)[j]</C> is not <C>key.fold(j)</C>.</li>
        <li><C>split</C> takes a count up to 2<sup>32</sup>, and <C>fold</C> a number below it; past that breaks their <Link href="/docs/errors/contracts/require/">contract</Link>.</li>
        <li>The numbers come from Threefry-2x32 with 20 rounds, as JAX&apos;s keys do. Decision 0181 gives every step, so another language can repeat them.</li>
      </ul>
      <H2>Every call</H2>
      <Table header={KEYS.header} rows={KEYS.rows} wrapFirst />
      <P>
        <C>uniform</C> gives a number from 0.0 up to, not including, 1.0, made exactly, as <C>random.float()</C> makes
        one. <C>categorical</C> takes weights, not logits: for logits, use a tensor&apos;s{" "}
        <Link href="/docs/standard-library/tensors/softmax-and-sampling/">sample</Link>.
      </P>
      <H2>The normal distribution</H2>
      <P>
        <C>normal</C> gives a number from the standard normal distribution: mean 0, standard deviation 1. Like every
        keyed call, the same key gives the same number:
      </P>
      <Ex name="random/key-normal" />
      <ul className={list}>
        <li>A <C>Float32</C> normal takes one word of the key&apos;s numbers, and reads the normal&apos;s quantile from a fixed table with only <C>+</C> and <C>*</C>, so the CPU and the GPU give the same bits. Its numbers reach about ±6.3, each within 4 units in the last place of the true quantile.</li>
        <li>A <C>Float</C> normal takes four words, by Box–Muller, as <C>tensor.normal</C> does.</li>
        <li>The table is frozen: changing it would change every program&apos;s numbers.</li>
      </ul>
      <H2>Keys on the GPU</H2>
      <P>
        A <C>gpu fn</C> may take a key and call <C>fold</C>, with a <C>UInt32</C>, and <C>uniform</C> and{" "}
        <C>normal</C> of <C>Float32</C>, and gets the CPU&apos;s bits. So each item has its own number, whatever the
        GPU&apos;s thread count. A <C>map</C> runs such a <C>gpu fn</C> on the GPU when its lambda passes the
        key&apos;s fields, and the <C>gpu fn</C> makes the key from them:
      </P>
      <SpecCode file="14-standard-library/15-random.md" number="14.15" text="gpu fn noise" />
      <ul className={list}>
        <li>A <C>fold</C> with an <C>Int32</C>, as a <C>for</C> loop counts, is a compile error in a <C>gpu fn</C>, which says to write <C>key.fold(UInt32(i))</C>.</li>
        <li>On the GPU, each product is rounded before its add, even where the GPU would fuse them, so the bits stay the CPU&apos;s.</li>
        <li><C>tensor.random_from</C> and <C>tensor.normal_from</C> make whole tensors from a key.</li>
        <li>Without a key, every function draws from the system or from <C>random.seeded</C>, as before.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={51} label="spec 14.15 · keys" />
        <SrcRef file="docs/decisions/0181-keyed-random-numbers.md" label="decision 0181" />
        <SrcRef file={SRC} line={163} symbol="pub fn key" />
        <SrcRef file={SRC} line={176} symbol="pub type Key" />
        <SrcRef file={SRC} line={183} symbol="pub fn split" />
        <SrcRef file={SRC} line={198} symbol="pub fn fold" />
        <SrcRef file={SRC} line={209} symbol="pub fn uniform" />
        <SrcRef file={SRC} line={225} symbol="pub fn normal" />
        <SrcRef file={SRC} line={250} symbol="pub fn categorical" />
        <SrcRef file={SRC} line={277} symbol="pub fn shuffle" />
        <SrcRef file="compiler/backend/wgsl/src/random.rs" label="keys on the GPU" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/random-key-is-a-record-of-two-words.kav`} label="a record, tested" />
        <SrcRef file={`${TESTS}/random-keys-repeat-their-numbers.kav`} label="repeats, tested" />
        <SrcRef file={`${TESTS}/random-split-and-fold-give-new-keys.kav`} label="split and fold, tested" />
        <SrcRef file={`${TESTS}/random-keys-draw-from-threefry.kav`} label="Threefry, tested" />
        <SrcRef file={`${TESTS}/random-key-uniform-stays-below-one.kav`} label="uniform, tested" />
        <SrcRef file={`${TESTS}/random-key-categorical-follows-the-weights.kav`} label="categorical, tested" />
        <SrcRef file={`${TESTS}/random-key-categorical-needs-a-weight.kav`} label="weights needed, tested" />
        <SrcRef file={`${TESTS}/random-key-shuffle-is-a-permutation.kav`} label="shuffle, tested" />
        <SrcRef file={`${TESTS}/random-key-normal-is-the-standard-normal.kav`} label="normal, tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-draws-from-a-key.kav" label="on the GPU, tested" />
      </div>
    </>
  ),
};
