import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { TENSOR_SPEC, TENSOR_SRC, TENSOR_TESTS, tensorTable } from "./stdlib-tensor";

// ---------- Tensors: making them, and indexing ----------
//
// Spec 14.33's "Making tensors" and "Shape, items and indexing", and 2.19's
// many dimensions.

export const tensorMakeDoc: LessonDoc = {
  lead: "tensor.of, of_rows, zeros, ones, full and eye make a tensor from numbers; arange and linspace count; random and normal draw, the same under one seed on every machine, and random_from and normal_from draw from a key; from_bytes reads numbers stored as bytes, and view_bytes reads them in place from a mapped file.",
  simple: <>To start working with a grid of numbers you either write the numbers out, fill a shape with one number, or count along a line. Random ones come from the same generator as the rest of Kavach, so a seed gives the same numbers every time.</>,
  minutes: 5,
  before: ["standard-library/tensors"],
  body: (
    <>
      <Ex name="tensor/make" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>zeros</C>, <C>ones</C> and <C>eye</C> name the number type, as nothing else says it; <C>full</C>, <C>of</C> and <C>of_rows</C> take it from their numbers.</li>
        <li>A shape&apos;s sizes are 0 or more. <C>[]</C> is a shape too: one number and no dimensions.</li>
        <li><C>of_rows</C> requires every row as long; rows of different lengths break that <C>require</C>, a panic. Rows the compiler knows, as here, make it a compile error.</li>
      </ul>
      <Ex name="tensor/rows.fails" />
      <P>
        Not built yet: numbers with fixed places, such as <C>Decimal&lt;digits: 6, places: 2&gt;</C>. They are
        refused, as they would not be rounded. Use plain <C>Decimal</C>s:
      </P>
      <Ex name="tensor/fixed-places.fails" />
      <SrcRef file="tests/conformance/14-standard-library/a-tensor-has-no-fixed-places.kav" label="tested" />
      <H2>Counting</H2>
      <Ex name="tensor/ranges" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>arange</C> counts as <C>start..end</C> does: <C>end</C> is left out. Each number is worked out as <C>start + i * step</C>, so no rounding builds up. A step of 0 is a panic.</li>
        <li><C>linspace</C> gives <C>count</C> numbers with both ends included, and the last is exactly <C>end</C>.</li>
      </ul>
      <H2>Random numbers</H2>
      <P>
        <C>random</C>, <C>normal</C> and <C>random_int</C> draw through{" "}
        <Link href="/docs/standard-library/random-numbers/">std.random</Link>, in order. So{" "}
        <C>random.seeded(s) {"{ … }"}</C> gives the same tensor on every machine, and under <C>kavach test</C> the{" "}
        <C>Random</C> fake gives repeatable ones:
      </P>
      <Ex name="tensor/random" />
      <P>
        <C>random_int</C> draws each number exactly as <C>random.int</C> draws it, so under one seed a tensor of 10
        gives the same numbers as 10 calls of <C>random.int</C>:
      </P>
      <Ex name="tensor/random-int" />
      <P>
        One call draws at most 16,777,216 (2<sup>24</sup>) numbers, a 4,096 × 4,096 matrix. Asking for more breaks
        the function&apos;s <Link href="/docs/errors/contracts/require/">contract</Link>, a panic. A shape the
        compiler knows, as here, makes it a compile error:
      </P>
      <Ex name="tensor/random-int-bound.fails" />
      <P>The bound lets the tests <C>kavach test</C> makes from that contract end in time: they skip shapes it rules out.</P>
      <P>They need <C>uses Random</C>, as every random number does. <C>normal</C> uses the Box–Muller method, with <C>std.math</C>&apos;s functions, which give the same bits everywhere.</P>
      <H2>Random numbers from a key</H2>
      <P>
        <C>tensor.random_from&lt;T&gt;(key, shape)</C> and <C>tensor.normal_from&lt;T&gt;(key, shape, mean:, std:)</C>{" "}
        draw from a <Link href="/docs/standard-library/random-numbers/keys/">random key</Link> instead, with no{" "}
        <C>uses Random</C>. Number <C>i</C> depends only on the key and <C>i</C>, so the tensor is the same on any
        number of cores, and on the GPU:
      </P>
      <Ex name="tensor/random-key" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Number <C>i</C>, in <C>items</C> order, is made as <C>key.uniform&lt;T&gt;()</C> or <C>key.normal&lt;T&gt;()</C> makes number 0. <C>mean + std * z</C> is a multiply, then an add, each rounded.</li>
        <li>A tensor holds at most 2<sup>30</sup> numbers, a <C>require</C>: the key&apos;s words are counted in <C>UInt32</C>s, as the GPU counts them.</li>
        <li>They fail with a <C>MemoryError</C>, as <C>random</C> does, when the numbers would take more than the machine&apos;s memory.</li>
        <li>A <C>Float32</C> one is made by a <C>map</C> that may run on the GPU. A <C>Float</C> one stays on the CPU, as a <C>gpu fn</C> holds no <C>Float</C>.</li>
      </ul>
      <H2>From bytes</H2>
      <P>
        <C>tensor.from_bytes&lt;T&gt;(b, shape)</C> makes a tensor from numbers stored as bytes, such as a model&apos;s
        weights in a file. The bytes are little-endian, so a file reads the same on every machine:
      </P>
      <Ex name="tensor/from-bytes" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>T</C> is written, and is a number of fixed size, as for <Link href="/docs/standard-library/bytes/">b.as_list&lt;T&gt;()</Link>: <C>Int8</C> to <C>Int</C>, <C>UInt8</C> to <C>UInt64</C>, <C>Float32</C> or <C>Float</C>. Another type is a compile error.</li>
        <li><C>b</C> holds exactly as many numbers as the shape counts. A byte too many, or too few, breaks the <C>require</C>.</li>
        <li>A block of a file read with <C>fs.map(path, at:, len:)</C> becomes a tensor in one call. The numbers are copied once, so they need no alignment. <C>view_bytes</C>, below, reads them with no copy.</li>
        <li>Weights kept in blocks of 8 or 4 bits with a scale each, as GGUF&apos;s <C>Q8_0</C> and <C>Q4_0</C>, are a <Link href="/docs/standard-library/tensors/quantized-tensors/">Quantized</Link> tensor, used with no copy.</li>
      </ul>
      <H2>From a mapped file, with no copy</H2>
      <P>
        <C>tensor.view_bytes&lt;T&gt;(b, shape)</C> gives the tensor <C>from_bytes</C> gives, but when <C>b</C> came
        from <Link href="/docs/standard-library/files/reading/#mapping-a-file">fs.map</Link> it reads the numbers where the file is. A model too big to copy becomes a tensor at once,
        only the pages used are read, and programs that map one file share them:
      </P>
      <Ex name="tensor/view-bytes" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It takes the same <C>T</C> and has the same <C>require</C>s as <C>from_bytes</C>.</li>
        <li><strong className="text-ink">The one exception to values.</strong> Such a tensor follows the rules of a mapped <C>Bytes</C>: another program&apos;s writes to the file can show in it, and a file made shorter ends the program at the next read past its end on Linux and macOS. Replacing the file is safe. Inside the program it is a value, as nothing in the program writes the file.</li>
        <li><strong className="text-ink">Copied on the first change.</strong> The first change to the tensor, or to a list taken from its <C>items</C>, copies all its numbers into the program&apos;s memory, as <C>tuned</C> above shows. A program that changes its weights, as fine-tuning does, should use <C>from_bytes</C>.</li>
        <li><strong className="text-ink">Aligned numbers only.</strong> The numbers are read in place when <C>at % 8 == 0</C> and <C>len % 8 == 0</C>, whatever <C>T</C> is. Otherwise they are copied once, which is not an error. GGUF aligns each tensor&apos;s data to 32 bytes, and safetensors pads its header to 8.</li>
        <li>Bytes that aren&apos;t mapped, the interpreter, the fake file system of <C>kavach test</C> and a big-endian processor copy too. A copy changes nothing a program can see.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={319} symbol="fn view_bytes" />
        <SrcRef file="runtime/native/src/mapped_lists.rs" line={49} label="mapped_lists.rs · the view" />
        <SrcRef file="docs/decisions/0184-copy-free-views-of-mapped-bytes.md" label="decision 0184" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-view-bytes-reads-a-mapped-file-in-place.kav`} label="in place, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-view-bytes-needs-a-fixed-size-number.kav`} label="a fixed size, tested" />
      </div>
      <H2>Converting</H2>
      <P><C>Tensor&lt;U&gt;(t)</C> converts each number to <C>U</C>, as <C>U(x)</C> converts one:</P>
      <Ex name="tensor/convert" />
      <H2>Too big for memory</H2>
      <P>
        <C>full</C>, <C>zeros</C>, <C>ones</C>, <C>eye</C>, <C>arange</C>, <C>linspace</C>, <C>random</C>,{" "}
        <C>normal</C>, <C>random_from</C> and <C>normal_from</C> fail with a <Link href="/docs/errors/running-out-of-memory/">MemoryError</Link> before making any number when their
        numbers would take more than the machine&apos;s physical memory, as <C>system.memory().total</C> gives it.
        Each number counts at its own size: 8 bytes for a <C>Float</C>, 4 for a <C>Float32</C>. So a trainer can try a
        smaller batch:
      </P>
      <Ex name="tensor/too-big" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>They fail the same way when the system won&apos;t give the memory. Not handled, the error is a panic.</li>
        <li>Under <C>kavach test</C> the limit is 1 GB, counted the same way, so a generated shape never takes the machine&apos;s memory.</li>
      </ul>
      <H2>Every call</H2>
      {tensorTable("Making tensors")}
      <Note>
        Not built yet: the <C>dims:</C> in these result types. Today each gives a plain <C>Tensor&lt;T&gt;</C>, and a
        program writes <C>Tensor&lt;T&gt;</C> too: <C>fn f(t: Tensor&lt;Float&gt;)</C>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${TENSOR_SPEC}`} label="spec 14.33 · making tensors" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={297} symbol="fn of" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={340} symbol="fn arange" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={375} symbol="fn random" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={392} symbol="fn random_from" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={400} symbol="fn normal_from" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-random-from-is-the-keys-numbers.kav`} label="random_from and normal_from, tested" />
        <SrcRef file="docs/decisions/0181-keyed-random-numbers.md" label="decision 0181" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={306} symbol="fn from_bytes" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-from-bytes-reads-little-endian-numbers.kav`} label="from_bytes, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-from-bytes-reads-a-mapped-file.kav`} label="a mapped file, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-from-bytes-needs-a-fixed-size-number.kav`} label="a fixed size, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-from-bytes-of-the-wrong-length-panics.kav`} label="the wrong length, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-past-the-machines-memory-fails-with-a-memory-error.kav`} label="past the machine's memory, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-arange-too-big-fails-with-a-memory-error.kav`} label="arange too big, tested" />
        <SrcRef file="tests/conformance/11-testing/a-tensor-past-1-gb-fails-under-test.kav" label="1 GB under kavach test, tested" />
        <SrcRef file="runtime/process/src/machine.rs" line={87} symbol="pub fn past_memory" label="the limit: the machine's memory" />
        <SrcRef file="stdlib/system/system.kav" line={71} symbol="pub fn memory" label="system.memory, in std.system" />
        <SrcRef file="docs/spec/05-errors.md" line={426} symbol="system.memory().total" label="spec 5.10 · a tensor's limit" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-arange-counts-by-its-step.kav`} label="arange, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-linspace-ends-exactly-at-end.kav`} label="linspace, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-eye-has-ones-on-the-diagonal.kav`} label="eye, tested" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={409} symbol="fn random_int" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-random-repeats-under-a-seed.kav`} label="random, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-random-int-draws-as-random-int-does.kav`} label="random_int as random.int, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-random-int-draws-many-at-once.kav`} label="many at once, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-random-int-over-its-bound-panics.kav`} label="the bound, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-conversion-converts-each-number.kav`} label="converting, tested" />
      </div>
    </>
  ),
};

export const tensorIndexDoc: LessonDoc = {
  lead: "t[i, j] reads one number, with one index per dimension; t[0:2, :, #1] is a slice of each dimension, as NumPy writes them. #k counts from the end of its own dimension.",
  simple: <>A list needs one number to find an item; a grid needs two, the row and the column. A tensor takes one for each of its dimensions, separated by commas.</>,
  minutes: 5,
  before: ["standard-library/tensors", "collections/indexing-and-slicing"],
  body: (
    <>
      <Ex name="tensor/index" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each place between the commas is a number, <C>#k</C> or a slice, as for a list (<Link href="/docs/collections/indexing-and-slicing/">Indexing and Slicing</Link>).</li>
        <li><C>get(at)</C> gives <C>none</C> where <C>t[…]</C> would panic, as a list&apos;s <C>get</C> does.</li>
        <li><C>item()</C> gives the one number of a tensor that holds exactly one, of any shape.</li>
      </ul>
      <P><C>t[…]</C> requires each index in range. Breaking it is a contract failure that names the condition:</P>
      <Ex name="tensor/out-of-range.panics" />
      <P>
        It also requires one number for each dimension. NumPy gives row 1 for <C>t[1]</C> of a matrix; here it breaks
        the same <C>require</C>, so write the row as a slice, <C>t[1, :]</C>:
      </P>
      <Ex name="tensor/one-number.panics" />
      <P><C>item()</C> requires a tensor of one number:</P>
      <Ex name="tensor/item.panics" />
      <H2>Slices</H2>
      <P>
        A key with a slice gives a new tensor. A slice keeps its dimension, and a number drops it. Fewer places than
        dimensions take the rest whole:
      </P>
      <Ex name="tensor/slice" />
      <H2>Setting a number</H2>
      <P><C>t[i, j] = v</C> changes one number of a <C>let</C> tensor. The tensor is a value, so its copies keep their numbers:</P>
      <Ex name="tensor/set" />
      <H2>Setting a slice</H2>
      <P>
        <C>t[0, :] = u</C> sets every number the slice picks. <C>u</C> is a tensor broadcast to the slice&apos;s shape,
        or one number that each of them takes:
      </P>
      <Ex name="tensor/set-slice" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>u</C> is read whole before any number changes, so <C>g[1:, :] = g[:#1, :]</C> moves rows down, as NumPy does.</li>
        <li>The slice is clamped first, as every slice is.</li>
      </ul>
      <P>A shape that doesn&apos;t broadcast to the slice&apos;s is a panic naming both:</P>
      <Ex name="tensor/set-slice-shape.panics" />
      <H2>Every call</H2>
      {tensorTable("Shape, items and indexing")}
      <P>
        A tensor is indexed through the same interfaces as a program&apos;s own types, with a key of any length: a
        list of <C>Part</C>s. See <Link href="/docs/types/operators-for-your-types/">Operators for Your Types</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${TENSOR_SPEC}`} label="spec 14.33 · indexing" />
        <SrcRef file="docs/spec/02-types/19-indexing-and-slicing.md" label="spec 2.19 · many dimensions" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={58} symbol="fn index" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={77} symbol="fn slice" />
        <SrcRef file={`${TENSOR_SRC}/tensor.kav`} line={86} symbol="fn index_set" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-index-takes-a-number-per-dimension.kav`} label="tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-slice-keeps-its-dimensions.kav`} label="slices, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-index-set-changes-one-number.kav`} label="setting, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-get-gives-none-out-of-range.kav`} label="get, tested" />
        <SrcRef file={`${TENSOR_TESTS}/tensor-len-dims-and-item.kav`} label="len, dims, item, tested" />
      </div>
    </>
  ),
};
