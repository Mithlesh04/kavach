import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, Note, P } from "./parts";
import { TENSOR_SRC, TENSOR_TESTS } from "./stdlib-tensor";

// ---------- Tensors › Quantized tensors ----------
//
// Spec 14.35: Quantized tensors, part of std.tensor (stdlib/tensor/
// quant.kav). Q8 and Q4 blocks laid out as GGUF's Q8_0 and Q4_0, made
// from their bytes with no copy, dequantize, and q @ x in Floats.

const SPEC = "docs/spec/14-standard-library/35-quantized.md";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const tensorQuantDoc: LessonDoc = {
  lead: "A Quantized tensor keeps numbers in 8 or 4 bits, in blocks of 32 that share one scale, laid out byte for byte as llama.cpp's GGUF files keep Q8_0 and Q4_0. A model's weights are used as the file holds them, and q @ x multiplies them by a vector.",
  simple: <>A language model is mostly a huge table of numbers. Kept as full floats it may not fit in memory, so model files keep each number in 8 or even 4 bits, with one shared scale for every 32. It is like writing prices in whole rupees plus one note saying &quot;times 0.5&quot; for the whole row.</>,
  minutes: 6,
  before: ["standard-library/tensors", "standard-library/tensors/linear-algebra"],
  body: (
    <>
      <P>
        <C>Quant</C>, <C>Quantized</C> and <C>t.quantize</C> are part of <C>std.tensor</C>, written in Kavach in{" "}
        <C>stdlib/tensor/quant.kav</C>; <C>use std.tensor</C> brings them in. Here a matrix of 2 rows of 32 numbers is
        quantized to 8 bits, then multiplied by a vector of ones:
      </P>
      <Ex name="tensor/quantize" />
      <ul className={list}>
        <li>Each row is one block of 32 numbers: 2 bytes of scale and 32 bytes of whole numbers, 34 bytes, so 68 in all.</li>
        <li>The first number of row 1 was 4.0. It comes back as 65 steps of the block&apos;s scale, 0.06201171875: near, not exact.</li>
        <li>Each row&apos;s sum should be 62.0 and 190.0; the product of the quantized rows comes near.</li>
      </ul>
      <H2>Every name</H2>
      <OpTable
        title="Quantizing and using a quantized tensor"
        sample="tensor/t-quant"
        formHeader="Written"
        resultNote="w is the [2, 32] matrix above, q is w.quantize(Quant.Q4), and x is 32 ones. Each example is printed."
        rows={[
          ["t.quantize(Quant.Q8)", "8 bits", "Blocks of 32 numbers of 8 bits, as GGUF's Q8_0: 34 bytes a block", "w.quantize(Quant.Q8).blocks.len()"],
          ["t.quantize(Quant.Q4)", "4 bits", "Blocks of 32 numbers of 4 bits, as Q4_0: 18 bytes a block", "w.quantize(Quant.Q4).blocks.len()"],
          ["Quantized(format:, shape:, blocks:)", "From bytes", "A quantized tensor of bytes as a file holds them, not copied", "Quantized(format: Quant.Q4, shape: [2, 32], blocks: q.blocks).shape"],
          ["q.format", "Layout", "Quant.Q8 or Quant.Q4", "q.format"],
          ["q.shape", "Shape", "Its size in each dimension", "q.shape"],
          ["q.blocks", "Bytes", "Its blocks, to write to a file", "q.blocks.len()"],
          ["q.dequantize()", "Back to floats", "A Tensor<Float32>: each number its block's scale times its whole number, exactly", "q.dequantize()[1, 0]"],
          ["q @ x", "Product", "A quantized matrix [n, k] times a Float32 vector [k]: a vector [n]", "(q @ x).items"],
        ]}
      />
      <P>
        Four bits are coarser than eight: the same row 1 comes back as 3.9375 instead of 4.0, and its sum as 189.0.
      </P>
      <H2>The blocks</H2>
      <P>
        The numbers are in <C>items</C> order, cut into blocks of 32, so the last size of the shape is a multiple of
        32. Each block starts with its <strong className="text-ink">scale</strong> <C>d</C>, a 16-bit float in two
        bytes, little-endian. Its whole numbers follow:
      </P>
      <ul className={list}>
        <li><strong className="text-ink">Q8:</strong> 32 bytes, each a whole number <C>q</C> from -128 to 127. The number is <C>d × q</C>.</li>
        <li><strong className="text-ink">Q4:</strong> 16 bytes, two numbers in each: byte <C>i</C> holds number <C>i</C> in its low four bits and number <C>i + 16</C> in its high four. Each is <C>n</C> from 0 to 15, and the number is <C>d × (n - 8)</C>.</li>
      </ul>
      <P>Here one Q4 block is written by hand, with the scale 0.5:</P>
      <Ex name="tensor/q4-block" />
      <P>
        Bytes of the wrong length break the record&apos;s <Link href="/docs/errors/contracts/invariant/">invariant</Link>{" "}
        where it is made: one block for every 32 numbers, 34 bytes for Q8 or 18 for Q4.
      </P>
      <Ex name="tensor/quant-bytes.panics" />
      <ul className={list}>
        <li><strong className="text-ink">No copy.</strong> The tensor holds <C>blocks</C> as they are, so bytes from <Link href="/docs/standard-library/files/reading/#mapping-a-file">fs.map</Link> stay mapped: a model of many gigabytes is used where the file is.</li>
        <li><C>dequantize</C> is exact: a 16-bit scale has 11 bits and <C>q</C> at most 8, so their product fits a <C>Float32</C>.</li>
      </ul>
      <H2>How a block&apos;s scale is chosen</H2>
      <P>
        <C>quantize</C> picks each block&apos;s scale from its numbers, rounded up to a 16-bit float, then each whole
        number as the nearest step. Every step is worked out as a <C>Float</C>, so the bytes are the same on every
        machine:
      </P>
      <Ex name="tensor/q8-scale" />
      <ul className={list}>
        <li><strong className="text-ink">Q8:</strong> the scale is the largest size in the block over 127, rounded up. Here that is 1.0 / 127, rounded up to the 16-bit float <C>0x2009</C>, so 1.0 is 127 steps and -0.5 is -63.</li>
        <li><strong className="text-ink">Q4:</strong> the scale is minus the block&apos;s number of largest size over 8, its size rounded up.</li>
        <li>Since the scale is rounded up, every number comes back within half a step for Q8. llama.cpp rounds the scale to the nearest instead, so a <C>q</C> may differ by one from its quantizer.</li>
        <li>It requires a last size that is a multiple of 32, and numbers that are finite and small enough for each scale to fit a 16-bit float (up to 65504).</li>
      </ul>
      <H2>The product</H2>
      <P>
        <C>q @ x</C> multiplies a quantized matrix by a vector: what each new token of a language model needs. Each
        block&apos;s 32 products are added as <C>Float</C>s in order, times the block&apos;s scale, and the row&apos;s
        total is rounded once to <C>Float32</C>. So the result has the same bits on every machine, and is closer than{" "}
        <C>q.dequantize() @ x</C>, which adds in <C>Float32</C>.
      </P>
      <P>Sizes that don&apos;t match are a panic that names both shapes, as for <C>@</C> of two tensors:</P>
      <Ex name="tensor/quant-shape.panics" />
      <Note>
        Not yet: GGUF&apos;s K-quants (<C>Q4_K</C>, <C>Q5_K</C>, <C>Q6_K</C>), <C>Q5_0</C> and <C>Q4_1</C>; a product
        with a matrix <C>x</C>, for many tokens at once; quantized tensors on the GPU; and llama.cpp&apos;s faster,
        less close product of two 8-bit vectors.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.35 · quantized tensors" />
        <SrcRef file={`${TENSOR_SRC}/quant.kav`} line={18} symbol="pub type Quant" />
        <SrcRef file={`${TENSOR_SRC}/quant.kav`} line={22} symbol="pub type Quantized" />
        <SrcRef file={`${TENSOR_SRC}/quant.kav`} line={70} symbol="pub fn quantize" />
        <SrcRef file={`${TENSOR_SRC}/quant.kav`} line={49} symbol="pub fn matmul" label="q @ x" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TENSOR_TESTS}/quantized-q8-blocks-from-known-bytes.kav`} label="Q8 bytes, tested" />
        <SrcRef file={`${TENSOR_TESTS}/quantized-q4-blocks-from-known-bytes.kav`} label="Q4 bytes, tested" />
        <SrcRef file={`${TENSOR_TESTS}/quantized-q8-round-trip-within-half-a-step.kav`} label="within half a step, tested" />
        <SrcRef file={`${TENSOR_TESTS}/quantized-product-matches-the-dequantized-product.kav`} label="the product, tested" />
      </div>
    </>
  ),
};
