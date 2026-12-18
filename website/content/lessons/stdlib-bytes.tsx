import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadSample } from "@/lib/samples";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- Bytes ----------

/** One row per number type: each sample line's type and bytes, with what that line printed. */
function numberTypes() {
  const sample = loadSample("bytes/as-list-types");
  const printed = (sample.output ?? "").split("\n");
  const lines = sample.code.split("\n").filter((l) => l.includes(".as_list<"));
  if (lines.length !== printed.length) throw new Error("bytes/as-list-types: a line of output for each type");
  const kind = (t: string) =>
    t.startsWith("Float") ? "A number with a fraction" : t.startsWith("U") ? "A whole number, never negative" : "A whole number, which can be negative";
  const rows = lines.map((line, i) => {
    const found = line.match(/(Bytes\(\[(.*)\]\))\.as_list<(\w+)>/);
    if (!found) throw new Error(`bytes/as-list-types: can't read ${line}`);
    const [, bytes, list, type] = found;
    return [`\`${type}\``, String(list.split(",").length), kind(type), `\`${bytes}\``, `\`${printed[i]}\``];
  });
  return { header: ["T", "Bytes each", "Reads", "From", "Gives"], rows };
}

export const bytesDoc: LessonDoc = {
  lead: "Bytes holds raw data: a file's contents, an image, a network message. It is stored compactly, one byte per byte.",
  simple: <>Underneath, every file, picture and network message is a long row of bytes. <C>Bytes</C> holds that row exactly as it is, without reading it as text, so you can store it, send it, check it for damage, or read the numbers in it.</>,
  minutes: 5,
  before: ["basics/strings"],
  body: (
    <>
      <Ex name="types/bytes" />
      <ModuleTable file="02-types/13-bytes.md" number="2.13" first="Written" />
      <H2>Checking data</H2>
      <Ex name="bytes/check" />
      <P>
        A checksum changes when the data does, even by one letter, so it shows data that was damaged on the way.{" "}
        <C>get</C> gives <C>none</C> past the end, where <C>b[i]</C> would stop the program.
      </P>
      <H2>Reading numbers</H2>
      <P>
        Data often holds numbers, such as a chunk of a file. <C>b.as_list&lt;T&gt;()</C> reads them all, without going
        through the bytes one by one. It gives <C>none</C> when the length isn&apos;t a whole number of them:
      </P>
      <Ex name="bytes/as-list" />
      <P><C>T</C> says how to read the bytes, and how many make one number:</P>
      <Table header={numberTypes().header} rows={numberTypes().rows} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The bytes are little-endian, smallest part first. Nearly all files and processors use that order, so data
          reads the same on every machine.
        </li>
        <li>The list is a copy, made in one go, with no work for each number. Changing the list leaves the bytes as they were.</li>
        <li>Any other type is refused, and so is leaving the type out:</li>
      </ul>
      <Ex name="bytes/as-list-other-type.fails" />
      <Ex name="bytes/as-list-no-type.fails" />
      <H2>One number at a place</H2>
      <P>
        A file format or a network message puts each number at its own place. <C>b.read&lt;T&gt;(at)</C> reads the
        one whose bytes start at <C>at</C>, and <C>Bytes.of&lt;T&gt;(n)</C> gives a number&apos;s bytes, to build a
        message with <C>+</C>:
      </P>
      <Ex name="bytes/read-of" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The bytes are little-endian unless <C>big_endian: true</C>, the order network protocols and some file formats use.</li>
        <li>A <C>read</C> whose bytes don&apos;t all fit gives <C>none</C>, as <C>b.get(i)</C> does past the end. So does a negative <C>at</C>.</li>
        <li><C>T</C> is a number of fixed size, as for <C>as_list</C>:</li>
      </ul>
      <Ex name="bytes/read-other-type.fails" />
      <H2>A whole list as bytes</H2>
      <P>
        <C>Bytes.of_list&lt;T&gt;(xs)</C> is the reverse of <C>as_list</C>: every number in the list as bytes, in
        order, to write to a file or send. It copies them all at once, instead of joining a <C>Bytes.of</C> for each
        number:
      </P>
      <Ex name="bytes/of-list" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each number&apos;s bytes are as <C>Bytes.of&lt;T&gt;</C> gives them, little-endian unless <C>big_endian: true</C>.</li>
        <li><C>as_list&lt;T&gt;</C> reads them back, so the round trip gives the same list.</li>
        <li><C>T</C> is a number of fixed size, and must be written:</li>
      </ul>
      <Ex name="bytes/of-list-no-type.fails" />
      <SrcRef file="tests/conformance/02-types/bytes-of-list-gives-a-lists-bytes.kav" label="Bytes.of_list, tested" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/02-types/bytes-read-numbers-at-a-place.kav" label="read, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-of-gives-a-numbers-bytes.kav" label="Bytes.of, tested" />
        <SrcRef file="tests/conformance/02-types/read-needs-a-fixed-size-number.kav" label="fixed-size numbers, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/13-bytes.md" label="spec 2.13 · bytes" />
        <SrcRef file="tests/conformance/02-types/bytes-read-as-numbers.kav" label="reading numbers, tested" />
        <SrcRef file="tests/conformance/02-types/as-list-needs-a-fixed-size-number.kav" label="only fixed-size numbers, tested" />
      </div>
      <H2>Writing a number in place</H2>
      <P>
        Some numbers are known only once the rest is built: a length written before its body, a checksum in a
        header. <C>b.write&lt;T&gt;(at, n)</C> writes the bytes of <C>n</C> over <C>b</C>&apos;s, from <C>at</C> on:
      </P>
      <Ex name="bytes/write" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Only <C>b</C> changes, as <C>xs.push(x)</C> changes only <C>xs</C>: <C>kept</C> still holds the bytes as they were. Nothing is copied when nothing else holds them.</li>
        <li>The bytes are little-endian unless <C>big_endian: true</C>. A single byte is <C>b.write&lt;UInt8&gt;(i, x)</C>; <C>b[i] = x</C> stays an error.</li>
        <li>A write never makes <C>b</C> longer. One that doesn&apos;t fit panics, as <C>b[i]</C> past the end does:</li>
      </ul>
      <Ex name="bytes/write-out-of-range.panics" />
      <P>It changes <C>b</C>, so <C>b</C> must be a <C>let</C>:</P>
      <Ex name="bytes/write-const.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/checker/src/more_methods.rs" line={57} symbol="fn bytes_write" label="b.write, the check" />
        <SrcRef file="tests/conformance/02-types/bytes-write-numbers-in-place.kav" label="write, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-write-out-of-range-panics.kav" label="out of range, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-write-needs-a-let.kav" label="needs a let, tested" />
      </div>
      <H2>Varints</H2>
      <P>
        Protocol Buffers, DWARF and WebAssembly write many numbers in a form of their own length, unsigned LEB128:
        seven bits in each byte, the lowest first, and the top bit set in every byte but the last.{" "}
        <C>b.read_varint(at)</C> reads one. It gives the number, <C>value</C>, and where the bytes after it start,{" "}
        <C>next</C>, so reading goes on from there:
      </P>
      <Ex name="bytes/varint" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It gives <C>none</C> when the bytes end before the number does, when <C>at</C> is outside them, and when the number doesn&apos;t fit 64 bits.</li>
        <li>A number written with more bytes than it needs reads the same.</li>
        <li>It is written in Kavach, in <C>std.bytes</C>, and needs no <C>use</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/bytes/bytes.kav" line={14} symbol="fn read_varint" label="read_varint, in std.bytes" />
        <SrcRef file="tests/conformance/02-types/bytes-read-varints.kav" label="varints, tested" />
      </div>
      <P>
        DWARF and WebAssembly write signed numbers in signed LEB128: the same seven bits in each byte, and the
        highest of the last byte&apos;s seven bits is the sign. <C>b.read_svarint(at)</C> reads one as an{" "}
        <C>Int</C>, and gives <C>none</C> in the same cases as <C>read_varint</C>. Protocol Buffers&apos; signed{" "}
        <C>sint64</C> is another form, &quot;zigzag&quot;, which <C>read_varint</C> reads.
      </P>
      <P>
        <C>b.push_varint(n)</C> and <C>b.push_svarint(n)</C> write them: <C>n</C> in as few bytes as it needs, added
        to the end of <C>b</C>, as <C>xs.push(x)</C> adds an item. <C>push_varint</C> takes a <C>UInt64</C>,{" "}
        <C>push_svarint</C> an <C>Int</C>. Reading the bytes back gives the same number:
      </P>
      <Ex name="bytes/push-varint" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>They change <C>b</C>, so <C>b</C> must be a <C>let</C>, as for <C>b.write</C>.</li>
        <li>Only <C>b</C> changes: another variable holding the same bytes keeps them. Nothing is copied when nothing else holds them.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/bytes/bytes.kav" line={47} symbol="fn read_svarint" label="read_svarint, in std.bytes" />
        <SrcRef file="compiler/kir/src/rt_op/ops/collections.ops" line={249} symbol="Bytes.push_varint" label="push_varint, push_svarint" />
        <SrcRef file="runtime/core/src/numbers.rs" line={78} symbol="pub fn push_varint" label="the encoding" />
        <SrcRef file="tests/conformance/02-types/bytes-read-signed-varints.kav" label="read_svarint, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-push-varints.kav" label="push_varint, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-push-signed-varints.kav" label="push_svarint, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-push-varint-needs-a-let.kav" label="needs a let, tested" />
      </div>
      <H2>Text from part of the bytes</H2>
      <P>
        A line read from a file or a network often holds words at known places. <C>b.text(start, end)</C> gives the
        bytes from <C>start</C> up to <C>end</C> as text, copied once, with no <C>Bytes</C> in between:
      </P>
      <Ex name="bytes/text-range" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Places past the end are clamped, as a slice clamps them: <C>end: 100</C> stops at the last byte.</li>
        <li>Bytes that aren&apos;t valid UTF-8 give <C>none</C>, as <C>b.text()</C> does.</li>
        <li><C>b[start:end].text()</C> does the same, also copying the text once.</li>
      </ul>
      <SrcRef file="tests/conformance/02-types/bytes-text-of-a-range.kav" label="text of a range, tested" />
      <P>
        <C>String(b)</C> isn&apos;t the text: it is the printed form, with the bytes in hexadecimal. That is rarely
        what was meant, so it gets a warning:
      </P>
      <Ex name="bytes/string.warns" />
      <SrcRef file="tests/conformance/02-types/the-printed-form-of-bytes-warns.kav" label="the warning, tested" />
      <H2>A fixed length</H2>
      <P>
        <C>Bytes&lt;len: 32&gt;</C> is exactly 32 bytes: a hash, a key, a field of a file format.{" "}
        <C>crypto.sha256</C> gives one, so a function can say in its type that it returns a digest:
      </P>
      <Ex name="bytes/fixed" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A <C>Bytes&lt;len: n&gt;</C> may go wherever <C>Bytes</C> may.</li>
        <li>Plain <C>Bytes</C> become a <C>Bytes&lt;len: n&gt;</C> only through <C>try</C> or <C>catch</C>, which fails with a <C>SizeError</C> when the length is another.</li>
        <li><C>a + b</C> and the methods that make new bytes give plain <C>Bytes</C>.</li>
        <li>The number in the type works as for lists: see <Link href="/docs/types/generics/">Generics</Link>.</li>
      </ul>
      <P>An index written as a number is checked while compiling:</P>
      <Ex name="bytes/fixed-index.fails" />
      <P><C>Bytes([…])</C> of a list literal of <C>n</C> numbers is a <C>Bytes&lt;len: n&gt;</C>, so it doesn&apos;t fit another length:</P>
      <Ex name="bytes/fixed-literal.fails" />
      <P>
        Two <C>Bytes</C> of different lengths still compare, with <C>==</C> and the order comparisons, whatever lengths
        their types fix:
      </P>
      <Ex name="bytes/fixed-compare" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0137-numbers-in-types.md" label="decision 0137" />
        <SrcRef file="tests/conformance/02-types/fixed-bytes-fit-where-bytes-are-expected.kav" label="fixed length, tested" />
        <SrcRef file="tests/conformance/02-types/fixed-bytes-index-past-the-end-is-an-error.kav" label="index, tested" />
        <SrcRef file="tests/conformance/02-types/bytes-of-a-list-literal-have-its-length.kav" label="literals, tested" />
        <SrcRef file="docs/spec/02-types/13-bytes.md" line={132} label="spec 2.13 · comparing lengths" />
      </div>
      <H2>In JSON</H2>
      <P>
        JSON has no bytes, so <C>Bytes</C> is written as base64 text, as Protocol Buffers&apos; JSON and OpenAPI write
        them. Decoding reads the URL-safe alphabet too, with or without padding:
      </P>
      <Ex name="json/bytes-base64" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It holds for a bare value as for a field, and in lists, dicts and optionals.</li>
        <li>Text that isn&apos;t base64 is a <C>Mismatch</C> error.</li>
        <li>A <C>spawn process</C> passes <C>Bytes</C> this way too.</li>
        <li><C>ask&lt;T&gt;</C> still refuses <C>Bytes</C>: models write base64 badly.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/02-types/12-json.md" label="spec 2.12 · Bytes in JSON" />
        <SrcRef file="tests/conformance/02-types/json-writes-bytes-as-base64.kav" label="base64, tested" />
        <SrcRef file="tests/conformance/09-concurrency/spawn-process-passes-bytes.kav" label="spawn process, tested" />
      </div>
      <Note>Files are read as <C>Bytes</C> with <C>fs.read_bytes</C>, or in pieces with <C>fs.chunks</C>: see <Link href="/docs/standard-library/files/reading/">Reading files</Link>.</Note>
    </>
  ),
};
