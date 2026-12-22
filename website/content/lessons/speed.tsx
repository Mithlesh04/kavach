import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { RaceChart } from "@/components/race-chart";
import { RadixDemo } from "@/components/radix-demo";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import { VerifyBlock } from "@/components/verify-block";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P } from "./parts";
import { BigSortsOnServer } from "./server-runs";
import { Table } from "./spec-table";

// ---------- How Kavach Is Fast ----------

// Each way, the page that shows it, and what it saves (the pages hold the
// measured numbers, read from the benchmark READMEs).
const ways: [way: string, saves: string, page: string][] = [
  ["Native machine code", "kavach build compiles a program to machine code, through LLVM where it can and Cranelift otherwise, so no interpreter and no virtual machine runs it", "/docs/speed/native-executables/"],
  ["No garbage collector", "memory is freed the moment its last use ends, so a program never stops for a collector", "/docs/memory/automatic-memory/"],
  ["Values never alias", "a list has one owner, so the compiler can keep values in registers and split loops over the cores safely", "/docs/memory/values-not-references/"],
  ["Loops on all cores", "on cores before a for shares a long loop that adds up a total between the cores, with the one-core result exactly", "/docs/speed/loops-on-all-cores/"],
  ["Packed small numbers", "a list of bytes or Bools takes one byte per item, not eight, so more of them fit in the fast caches; 16- and 32-bit numbers take two and four", "/docs/speed/byte-packed-lists/"],
  ["Radix sort", "a list of 512 or more whole numbers sorts in a few passes by digit, not by comparing pairs", "/docs/speed/fast-sorting/"],
  ["Fused pipelines", "a chain of map, filter and sum whose functions only compute runs as one loop, with no list built between the steps", "/docs/collections/lists/map-filter-sum/"],
  ["The GPU", "a map with a gpu fn runs on the GPU, when there is one and the list and the work are big enough to gain", "/docs/speed/gpu/"],
];

export const howFastDoc: LessonDoc = {
  lead: "A program made with kavach build is fast because it does less work: no interpreter, no garbage collector, no copies it can avoid, and several cores when you ask for them.",
  simple: <>A fast cook wastes no steps rather than rushing. Kavach is fast the same way: it skips work that isn&apos;t needed, and when you mark a job that can be shared, it can share it among the computer&apos;s cores, and the result stays the same.</>,
  minutes: 4,
  body: (
    <>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">How</th>
              <th className="py-2 font-bold">What it saves</th>
            </tr>
          </thead>
          <tbody>
            {ways.map(([way, saves, page]) => (
              <tr key={way} className="border-b border-line align-top">
                <td className="py-2 pr-4 whitespace-nowrap"><Link href={page}>{way}</Link></td>
                <td className="py-2 text-muted">{saves}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        On the CPU, none of these change what a program prints: an <C>on cores</C> loop gives the one-core answer, and
        floats added with <C>+=</C> keep their order. The GPU gives the CPU&apos;s answers for whole numbers; a{" "}
        <C>Float32</C> may differ in its last bits there.
      </P>
      <P>
        This page is about programs made with <C>kavach build</C>. <C>kavach run</C> starts at once in an interpreter,
        which is slower and prints the same.
      </P>
      <Note>
        Every time and ratio on this site is read from a recorded run, most of them of programs you can run yourself
        with one command: see <Link href="/docs/benchmarks/">Benchmarks</Link>. They show where Kavach loses too.
      </Note>
    </>
  ),
};

// ---------- Byte-packed Lists ----------

export const packedDoc: LessonDoc = {
  lead: "In a built program, a list of small numbers is packed: [UInt8], [Int8] and [Bool] take one byte per item, and 16- and 32-bit numbers take two and four.",
  simple: <>Like packing small things in a small box instead of a big one: Kavach gives a small number only the bytes it needs, so many more fit in the processor&apos;s fast memory.</>,
  minutes: 3,
  before: ["collections/lists", "basics/data-types/sized-integers"],
  body: (
    <>
      <Ex name="speed/sub-packed" />
      <P>
        Nothing in the code changes: <C>len</C>, printing and indexing work as for any list. Only the memory differs.
        An <C>Int</C> takes 8 bytes, so eight bytes or eight <C>Bool</C>s fit where one <C>Int</C> does, and eight times as
        many fit in each line of the processor&apos;s cache:
      </P>
      <Table
        header={["List of", "Bytes per item"]}
        rows={[
          ["`UInt8`, `Int8`, `Bool`", "1"],
          ["`UInt16`, `Int16`", "2"],
          ["`UInt32`, `Int32`, `Float32`", "4"],
          ["`Int`, `UInt64`, `Float`, `Char`", "8"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Only a list of the numbers themselves is packed. In a list of records, each number field takes 8 bytes, whatever its type.</li>
        <li><C>kavach run</C> doesn&apos;t pack: the interpreter keeps every item its own way, and prints the same.</li>
      </ul>
      <H2>Bytes and checksums</H2>
      <Ex name="speed/sub-bytes" />
      <P><C>Bytes(list)</C> copies whole words at a time. <C>crc32c</C> uses the processor&apos;s own CRC instruction where it has one (SSE 4.2, on x86-64), and tables elsewhere, with the same result.</P>
      <H2>Still checked</H2>
      <Ex name="speed/sub-overflow.panics" />
    </>
  ),
  deeper: (
    <>
      <P>
        Both sides run on one core and use the processor&apos;s CRC instruction, so the checksum itself takes the same
        time in both. Most of the rest is building the list:
      </P>
      <RaceChart suite="bytes" id="crc" />
      <VerifyBlock suite="bytes" id="crc" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0030-byte-packed-lists.md" label="decision 0030" />
        <SrcRef file="docs/decisions/0045-packed-lists-of-small-numbers.md" label="decision 0045" />
        <SrcRef file="compiler/kir/src/list_layout.rs" symbol="pub fn packed_size" label="which lists are packed" />
        <SrcRef file="runtime/native/src/rt_bytes.rs" symbol="fn crc32c_fast" label="the CRC instruction" />
      </div>
    </>
  ),
};

// ---------- Fast Sorting ----------

export const radixDoc: LessonDoc = {
  lead: "In a built program, a list of 512 or more whole numbers sorts with a radix sort: a few passes by digit instead of comparing pairs.",
  simple: <>A post office doesn&apos;t sort letters by comparing them two at a time: it drops each into a box by its postcode, one digit after another. A radix sort sorts numbers the same way, which saves work on long lists.</>,
  minutes: 3,
  before: ["collections/sorting"],
  body: (
    <>
      <RadixDemo />
      <P>
        The drawing uses the ten decimal digits. Kavach&apos;s own digit is 8 bits, so it has 256 buckets. A digit that is
        the same in every number is skipped.
      </P>
      <H2>You write the same sort()</H2>
      <P>
        There is nothing to choose or switch on. Kavach looks at the length of the list when the program runs, so these
        two lines use two algorithms:
      </P>
      <Ex name="speed/sort-short-long" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Under 512 numbers:</strong> a sort that compares. For a short list, counting digits costs more than it saves.</li>
        <li><strong className="text-ink">512 or more:</strong> the radix sort, on one core.</li>
        <li><strong className="text-ink">65,536 or more:</strong> the list is first split into 256 buckets by its highest digit, so each bucket fits in the processor&apos;s cache. Numbers that differ only in their lowest 16 bits need no split.</li>
        <li><strong className="text-ink">1,048,576 or more:</strong> those buckets are sorted on up to 8 cores at once, with no <C>on cores</C> to write. <C>KAVACH_CORES=1</C> keeps it on one. The result is the same.</li>
      </ul>
      <P>
        The radix sort is for whole numbers of any size up to 64 bits, <C>Bool</C> and <C>Char</C>, and it uses a second
        list of the same length while it works. Text, floats and the rest need comparing, and so does <C>sort_by</C>: they
        use a stable merge sort. <C>kavach run</C> uses the merge sort for everything, with the same results. The whole
        list, with the reasons, is on <Link href="/docs/collections/sorting/">Sorting</Link>.
      </P>
    </>
  ),
  deeper: (
    <>
      <P>
        A million whole numbers, against C++&apos;s <C>std::sort</C>. Both run on one core, as the list is just under the
        length where Kavach uses more:
      </P>
      <RaceChart suite="sizes" id="sort-millions" />
      <P>With a thousand numbers there is little to gain, and the two are level:</P>
      <RaceChart suite="sizes" id="sort-thousands" />
      <VerifyBlock suite="sizes" id="sort-millions" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/native/src/radix.rs" symbol="pub fn sort" label="the radix sort, with its limits" />
        <SrcRef file="runtime/native/src/rt_text.rs" symbol="fn sort" label="which sort a list gets" />
        <SrcRef file="benchmarks/sizes/README.md" label="the benchmark, at four sizes" />
      </div>
    </>
  ),
};

// ---------- As Data Grows ----------

const tiers = [
  ["thousands", "Thousands"],
  ["millions", "Millions"],
  ["tens-of-millions", "Tens of millions"],
  ["hundreds-of-millions", "Hundreds of millions"],
];

export const sizesDoc: LessonDoc = {
  lead: "Speed at one size can mislead. The same reads and sorts at four sizes, from data that fits in the fastest cache to data that only fits in memory.",
  simple: <>A book on your desk is quick to reach; one in the basement is slow. A small list sits in the processor&apos;s fast memory, a huge one only in slower main memory, so this page measures speed at several sizes.</>,
  minutes: 4,
  before: ["speed/how-kavach-is-fast"],
  body: (
    <>
      <P>
        A thousand numbers fit in the processor&apos;s smallest, fastest cache. A hundred million fit in no cache, so
        every read that jumps somewhere new waits for main memory. The same programs run at each size, in Kavach, C++
        and Python.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">index</strong>: 50 million reads at random places in a list. The number of reads is the same at every size; only the list&apos;s size changes. Building the list is timed too, and that does grow.</li>
        <li><strong className="text-ink">sort</strong>: sorting the whole list, more work as it grows. These charts are for one core on each side. Built as usual, Kavach sorts 1,048,576 whole numbers or more on up to 8 cores: see <Link href="/docs/speed/fast-sorting/">Fast Sorting</Link>.</li>
        <li>Billions aren&apos;t measured: a billion whole numbers is 8 GB in Kavach and in C++, and several times that in Python, more than the test system&apos;s memory.</li>
      </ul>
      {(["index", "sort"] as const).map((bench) => (
        <section key={bench} aria-label={bench} className="flex flex-col gap-3">
          <H2>{bench === "index" ? "index: 50 million reads from a list of N items" : "sort: N whole numbers"}</H2>
          {tiers.map(([id, title]) => (
            <div key={id} className="flex flex-col gap-1.5">
              <p className="m-0 text-[13px] font-bold text-soft">{title}</p>
              <RaceChart suite="sizes" id={`${bench}-${id}`} />
            </div>
          ))}
        </section>
      ))}
      <BigSortsOnServer />
      <P>
        A list of a million still fits in the processor&apos;s caches. There Kavach&apos;s check of every index can show,
        as C++ doesn&apos;t check. Past the caches, the wait for memory hides it. Runs vary by up to about 10%, so read two
        close bars as level.
      </P>
      <P>Each program takes its size as <C>--items N</C>, so one command reproduces every size:</P>
      <VerifyBlock suite="sizes" id="index-millions" />
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>Why do reads get slower as the list grows, though the number of reads is the same?</>,
      options: ["The list stops fitting in the caches, so reads wait for main memory", "Bigger lists have slower indexes", "The language checks more bounds"],
      answer: 0,
      explain: "The work is identical; only where the data lives changes.",
    },
  ],
};

// ---------- Native Executables ----------

const native = loadProject("speed/native", ["hello.kav"]);

export const nativeDoc: LessonDoc = {
  lead: "kavach build turns a program into one executable file of native machine code that runs on its own: about half a megabyte for a program that only prints a line, and more as a program uses more.",
  simple: <>Your program becomes one file the computer understands directly, like a translated book that needs no translator at hand. Kavach&apos;s own runtime is packed inside it, so there is nothing of Kavach to install.</>,
  minutes: 3,
  before: ["tools/the-kavach-command"],
  body: (
    <>
      <CodeBlock code={native.files[0].code} file="hello.kav" />
      <Terminal commands session={"kavach build hello.kav\n./hello"} />
      <P>The executable prints what the program prints. To compile to machine code and run at once, without writing a file:</P>
      <Terminal session={native.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The runtime, memory, tasks and printing, is linked into the file: there is no virtual machine to install.</li>
        <li><C>kavach build</C> goes through LLVM, which takes longer and makes faster code. A program LLVM can&apos;t build yet, or a Kavach without LLVM&apos;s tools, goes through Cranelift.</li>
        <li><C>kavach run --native</C> always uses Cranelift, so don&apos;t measure speed with it: there an <C>on cores</C> loop, for one, stays on one core.</li>
        <li>Building needs the system&apos;s linker: the C++ Build Tools on Windows, a C compiler on Linux and macOS.</li>
        <li>Kavach&apos;s tests run on Windows and Linux. macOS is written but not yet tested.</li>
      </ul>
      <Note>
        On Windows, an executable needs nothing to be installed: only the Universal C runtime, which every Windows
        from 10 on has. It doesn&apos;t need the Visual C++ runtime (<C>VCRUNTIME140.dll</C>). On Linux, it needs the system&apos;s C library
        (glibc) to be about as new as on the machine that built it, or newer: so build on the oldest Linux you want to
        support.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0016-native-runtime-and-executables.md" label="decision 0016" />
        <SrcRef file="docs/decisions/0018-llvm-backend-through-llvm-tools.md" label="decision 0018 · LLVM" />
        <SrcRef file="compiler/pipeline/src/native.rs" symbol="pub fn build" label="LLVM, else Cranelift" />
        <SrcRef file="docs/spec/10-modules-and-packages/17-shipping-an-app.md" label="spec 10.17 · what an executable needs" />
      </div>
    </>
  ),
};
