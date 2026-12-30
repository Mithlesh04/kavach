import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { TENSOR_SPEC, TENSOR_SRC, TENSOR_TESTS, tensorTable } from "./stdlib-tensor";

// ---------- Tensors: reductions, sorting and joining ----------
//
// Spec 14.33's "Reductions by axis", "Sorting, joining and splitting", and
// "Softmax and sampling".

export const tensorReduceDoc: LessonDoc = {
  lead: "sum, prod, min, max, mean, var and std work on every number, or along one axis: m.sum(axis: 0) sums each column. A float sum is exact, so it is the same on every machine.",
  simple: <>Adding up a whole grid gives one number. Adding up each column gives a row of totals, one for each column: that is a sum along an axis.</>,
  minutes: 5,
  before: ["standard-library/tensors"],
  body: (
    <>
      <Ex name="tensor/reduce" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Without <C>axis:</C>, a reduction gives one number. With it, a tensor with that dimension taken out: <C>axis: 0</C> works down each column of a matrix, <C>axis: 1</C> along each row.</li>
        <li><C>min</C>, <C>max</C>, <C>mean</C>, <C>var</C> and <C>std</C> of every number give an optional, <C>none</C> when there are no numbers. <C>argmin</C> and <C>argmax</C> give the place of the first smallest or largest.</li>
        <li><C>var</C> and <C>std</C> divide by the count minus 1, as for lists; <C>correction: 0</C> is NumPy&apos;s form.</li>
        <li><C>cumsum</C> gives the running sums along the last axis, or along <C>axis:</C>, the shape kept.</li>
        <li><C>NaN</C> comes after every number, as in a list&apos;s <C>min</C> and <C>max</C>.</li>
      </ul>
      <H2>Exact float sums</H2>
      <P>
        A float sum is the true sum of its numbers, rounded once. No order changes it, so it has the same bits on
        every machine, core count and device. <C>mean</C> is that sum divided by the count, rounded once:
      </P>
      <Ex name="tensor/exact-sum" />
      <P>
        Adding one at a time would lose the <C>1.0</C> next to <C>1e20</C>, and give <C>0.0</C> or <C>1.0</C>{" "}
        depending on the order.
      </P>
      <H2>The norm</H2>
      <P>
        <C>norm()</C> is the square root of the sum of the squares, the length of a vector. With <C>axis:</C>, it is
        one for each row or column. The squares are summed exactly, as above, then the root is taken:
      </P>
      <Ex name="tensor/norm" />
      <P>
        It needs <C>T: Floating</C>, and is listed with{" "}
        <Link href="/docs/standard-library/tensors/linear-algebra/">linear algebra</Link>, as in the spec.
      </P>
      <H2>What is refused</H2>
      <P><C>mean</C>, <C>var</C>, <C>std</C> and <C>percentile</C> need a <C>T: Floating</C>. Convert whole numbers first, with <C>Tensor&lt;Float&gt;(t)</C>:</P>
      <Ex name="tensor/mean-int.fails" />
      <P>Axes count from 0, so a written negative one is a compile error, as <C>xs[-1]</C> is:</P>
      <Ex name="tensor/negative-axis.fails" />
      <P>Along an axis of size 0, <C>sum</C> gives 0 and <C>prod</C> 1; <C>min</C>, <C>max</C>, <C>argmin</C>, <C>argmax</C> and <C>mean</C> require an axis of size 1 or more:</P>
      <Ex name="tensor/empty-axis.panics" />
      <H2>Every reduction</H2>
      {tensorTable("Reductions by axis")}
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${TENSOR_SPEC}`} label="spec 14.33 · reductions" />
        <SrcRef file={`${TENSOR_SRC}/reduce.kav`} line={19} symbol="fn sum" />
        <SrcRef file={`${TENSOR_SRC}/reduce.kav`} line={87} symbol="fn mean" />
        <SrcRef file={`${TENSOR_SRC}/exact.kav`} line={205} symbol="fn sum (exact)" />
        <SrcRef file={`${TENSOR_SRC}/reduce.kav`} line={129} symbol="fn norm" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sum-along-an-axis.kav`} label="axes, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-float-sum-is-exact.kav`} label="exact sums, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-mean-var-and-std.kav`} label="mean, var, std, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-min-max-and-their-places.kav`} label="min and max, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-cumsum-runs-along-the-last-axis.kav`} label="cumsum, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-norm-is-the-root-of-the-squares.kav`} label="norm, tested" />
      </div>
    </>
  ),
};

export const tensorSortDoc: LessonDoc = {
  lead: "sort, argsort, unique and percentile order a tensor's numbers; concatenate, stack, split and split_at join tensors and cut them apart.",
  simple: <>Sorting puts numbers smallest first. Joining puts tensors end to end, or stacks them like sheets of paper; splitting cuts one into equal pieces.</>,
  minutes: 4,
  before: ["standard-library/tensors"],
  body: (
    <>
      <Ex name="tensor/sort" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>sort</C> and <C>argsort</C> work along the last axis, or along <C>axis:</C>. The sort is stable, so <C>argsort</C> gives the same indexes everywhere; <C>NaN</C> goes last.</li>
        <li><C>unique</C> gives every number once, sorted, all <C>NaN</C>s as one.</li>
        <li><C>percentile(q)</C> interpolates between the two nearest numbers, as NumPy&apos;s default; <C>q</C> is from 0 to 100.</li>
      </ul>
      <H2>Joining and splitting</H2>
      <Ex name="tensor/join" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>concatenate</C> puts the parts one after another along an axis; their other sizes must match.</li>
        <li><C>stack</C> puts parts of one shape along a new axis.</li>
        <li><C>split(count)</C> cuts equal parts, and <C>split_at(points)</C> cuts before each point.</li>
      </ul>
      <P><C>split</C> requires a count that divides the axis&apos;s size:</P>
      <Ex name="tensor/split.panics" />
      <H2>Every call</H2>
      {tensorTable("Sorting, joining and splitting")}
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${TENSOR_SPEC}`} label="spec 14.33 · sorting and joining" />
        <SrcRef file={`${TENSOR_SRC}/order.kav`} line={18} symbol="fn sort" />
        <SrcRef file={`${TENSOR_SRC}/order.kav`} line={54} symbol="fn percentile" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={433} symbol="fn concatenate" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sort-and-argsort.kav`} label="sorting, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-percentile-interpolates.kav`} label="percentile, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-concatenate-and-stack.kav`} label="joining, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-split-cuts-equal-parts.kav`} label="splitting, tested" />
      </div>
    </>
  ),
};

export const tensorSoftmaxDoc: LessonDoc = {
  lead: "softmax, log_softmax and logsumexp work along an axis without overflowing, even for numbers like 1000.0. t.sample(key, …) draws the next token from logits, the same index for the same key on every run.",
  simple: <>A model scores each possible next word. Softmax turns the scores into chances that add up to 1, and sampling picks one word by those chances, like spinning a wheel with bigger slices for likelier words. A key fixes how the wheel spins, so a run can be repeated exactly.</>,
  minutes: 5,
  before: ["standard-library/tensors/reductions", "standard-library/random-numbers/keys"],
  body: (
    <>
      <Ex name="tensor/softmax" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each lane&apos;s largest number is taken from every number before its <C>exp</C>, so no <C>exp</C> overflows. A softmax without that step gives <C>inf / inf</C>, a <C>NaN</C>, here.</li>
        <li><C>softmax</C> and <C>log_softmax</C> work along the last axis, or along <C>axis:</C>, and keep the shape. <C>logsumexp</C> is a reduction: one number, or with <C>axis:</C> a tensor with that axis taken out.</li>
        <li><C>log_softmax</C> stays finite where the <C>ln</C> of <C>softmax</C> would be <C>-inf</C>: <C>-1000.0</C> above.</li>
        <li>Each is worked out as a <C>Float</C>, its sum exact, and rounded once, so the bits are the same everywhere. Infinities and <C>NaN</C> give what PyTorch&apos;s give.</li>
      </ul>
      <H2>Sampling</H2>
      <P>
        <C>t.sample(key)</C> takes logits, a tensor of one dimension, and draws an index as likely as its number of{" "}
        <C>softmax</C>. The <Link href="/docs/standard-library/random-numbers/keys/">key</Link> alone decides which:
      </P>
      <Ex name="tensor/sample" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>temperature</C> divides the logits first. A <C>temperature</C> of 0 gives the first largest, and the key is not used.</li>
        <li><C>top_k</C> keeps only the <C>k</C> largest logits. <C>top_p</C> then keeps the fewest most likely ones whose probabilities reach <C>p</C>.</li>
        <li>A logit of <C>-inf</C> is never drawn, so setting one to <C>-inf</C> masks a token.</li>
        <li>It requires one dimension, no <C>NaN</C> or <C>inf</C>, a <C>temperature</C> of 0 or more, a <C>top_k</C> of 1 or more, and a <C>top_p</C> above 0 and at most 1.</li>
      </ul>
      <P>Draw each token with its own key, folded from one key by the step:</P>
      <SpecCode file="14-standard-library/33-tensor/02-softmax-and-sampling.md" number="14.33.2" text="tokens.push(logits.sample" />
      <Note>
        Not part of this version: sampling a batch, one index for each row of <C>[batch, vocab]</C> logits, and{" "}
        <C>min_p</C> and repetition penalties. The choices made to match PyTorch and Hugging Face are listed in the
        spec&apos;s open questions, for review.
      </Note>
      <H2>Every call</H2>
      {tensorTable("The calls", "14-standard-library/33-tensor/02-softmax-and-sampling.md", "14.33.2")}
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/33-tensor/02-softmax-and-sampling.md" label="spec 14.33 · softmax and sampling" />
        <SrcRef file={`${TENSOR_SRC}/reduce.kav`} line={150} symbol="fn softmax" />
        <SrcRef file={`${TENSOR_SRC}/reduce.kav`} line={158} symbol="fn log_softmax" />
        <SrcRef file={`${TENSOR_SRC}/reduce.kav`} line={166} symbol="fn logsumexp" />
        <SrcRef file={`${TENSOR_SRC}/order.kav`} line={110} symbol="fn sample" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TENSOR_TESTS}/tensor-softmax-takes-the-largest-first.kav`} label="large numbers, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-softmax-runs-along-an-axis.kav`} label="along an axis, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-log-softmax-stays-finite.kav`} label="log_softmax, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-logsumexp-of-large-numbers.kav`} label="logsumexp, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-softmax-of-infinities-follows-pytorch.kav`} label="infinities, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sample-follows-the-softmax.kav`} label="sample, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sample-at-temperature-zero-is-the-largest.kav`} label="temperature 0, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sample-top-k-keeps-the-largest.kav`} label="top_k, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sample-top-p-keeps-the-fewest.kav`} label="top_p, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-sample-needs-one-dimension.kav`} label="one dimension, tested" />
      </div>
    </>
  ),
};
