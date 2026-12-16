import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, Files, H2, Note, P } from "./parts";

// ---------- Choosing a GPU ----------
//
// Spec 15.6 (decision 0139): several GPUs of any vendor, numbered from 0,
// the best first. By default the system decides; code chooses with a
// block, an argument, `on gpu(n)` or `gpu(n) fn`; KAVACH_GPU and
// [run] gpu choose with no code change. The samples that run use a
// made-up GPU list (KAVACH_FAKE_GPUS), so no page prints this machine's GPUs.
// The lost-list story loses the GPU on purpose (KAVACH_FAKE_GPU_LOSS).

const TESTS = "tests/conformance/15-gpu";
const lostList = loadProject("gpu/lost-list", ["src/main.kav"]);

export const gpuChooseDoc: LessonDoc = {
  lead: "A machine may have several GPUs, of any vendors. Kavach numbers them from 0, the best first, sends each map to the least busy one, and splits a big one across them; gpu.on, on:, on gpu(n) and gpu(n) fn choose one yourself.",
  simple: <>A laptop often has two GPUs: a fast one on its own card and a slower one inside the processor. Kavach uses the fast one first and spreads work to the other when the first is busy. You can also point a job at one GPU, as you would send a parcel with one courier.</>,
  minutes: 6,
  before: ["speed/gpu/map-on-the-gpu", "speed/gpu/cpu-or-gpu"],
  body: (
    <>
      <H2>By default the system decides</H2>
      <P>A program needs no code to use the right GPU:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <strong>The devices are ranked once</strong>, at the first GPU work: GPUs on a card of their own, then the
          ones inside the processor, then the rest, each kind in the order the system lists them. The CPU comes last. A
          software GPU, which draws on the processor, runs work only when it is chosen. Drawing falls back to one when
          no other GPU opens: see{" "}
          <Link href="/docs/standard-library/gpu-screens/drawing-without-a-usable-gpu/">Drawing without a usable GPU</Link>.
        </li>
        <li><strong>New work goes to the least busy device</strong>; on a tie, the best ranked. A list already in one GPU&apos;s memory is worked on there.</li>
        <li><strong>A device that fails is skipped</strong> from then on: one that can&apos;t be opened, or runs out of memory. Its work goes to the next device, and to the CPU after the last.</li>
        <li><strong>A device that is lost is opened again</strong> at the next work that goes to it: its driver was reset, it was unplugged, or the system moved the program to another GPU. After a driver reset the GPU is usually there again. One that can&apos;t be opened again fails, as above. What it held is gone (below).</li>
        <li>
          <strong>Listing the devices takes at most 10 seconds.</strong> A GPU driver that doesn&apos;t answer by then
          leaves the program with no GPU: its GPU work runs on the CPU, and a device it names is missing (below). The
          program&apos;s end doesn&apos;t wait for that driver either: once its output is written and its finishing
          hooks have run, it ends at once.{" "}
          <SrcRef file="runtime/gpu/src/listing.rs" line={173} symbol="LIST_LIMIT" />{" "}
          <SrcRef file="runtime/gpu/src/listing.rs" line={266} symbol="a_listing_that_never_ends_is_given_up_at_its_limit" label="tested" />{" "}
          <SrcRef file="runtime/native/src/lib.rs" line={269} symbol="end_past_the_driver" />
        </li>
      </ul>
      <P>The results are the same on any device, so only the time shows where a <C>map</C> ran.</P>
      <H2>Choosing in the code</H2>
      <P>
        <C>gpu.devices()</C> lists the devices, the best first, each with its number. Four ways choose one. Here a
        made-up GPU list stands in for the machine&apos;s (<C>KAVACH_FAKE_GPUS</C>, below), so the output is the same
        on every machine:
      </P>
      <Files name="gpu/choose" first={["src/main.kav"]} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong>A block:</strong> <C>gpu.on(device) {"{ … }"}</C> runs every GPU <C>map</C>, <C>filter</C>, <C>sum</C>, <C>min</C> and <C>max</C> in it on <C>device</C>, and the GPU work of the tasks it spawns.</li>
        <li><strong>An argument:</strong> <C>xs.map(f, on: device)</C> runs that one <C>map</C> there. It wins over a block around it.</li>
        <li><strong>A value:</strong> <C>on gpu(n) x</C> runs the GPU work of <C>x</C> on device <C>n</C>, as <Link href="/docs/speed/loops-on-all-cores/#before-a-value">on cores</Link> works before a value.</li>
        <li><strong>A function:</strong> <C>gpu(n) fn</C> runs the maps of that function on device <C>n</C>.</li>
      </ul>
      <P>
        Where several choices cover one call, the nearest wins: the call&apos;s <C>on:</C>, then the innermost{" "}
        <C>gpu.on</C>, <C>on gpu(n)</C> or <C>on cpu</C> around it, then <C>gpu(n) fn</C>, then the settings, then the
        system. A choice says only where: whether a <C>map</C> is big enough for a GPU at all is decided as before.
      </P>
      <H2>Choosing needs uses Gpu</H2>
      <P>
        Listing or choosing a device needs the <C>Gpu</C> capability, so a reader of a function&apos;s first line sees
        that it picks hardware. A <C>gpu fn</C> and its <C>map</C> with no choice need nothing:
      </P>
      <Ex name="gpu/choose-needs-gpu.fails" />
      <H2>What is refused</H2>
      <P><C>on:</C> takes a device from <C>gpu.devices()</C>, not a number:</P>
      <Ex name="gpu/on-number.fails" />
      <P><C>gpu(n) fn</C> takes the number itself, written in the code, and numbers start at 0:</P>
      <Ex name="gpu/fn-number-const.fails" />
      <Ex name="gpu/negative-device.fails" />
      <P>One <C>map</C> runs on one GPU, so a lambda can&apos;t call <C>gpu(n) fn</C>s of two numbers:</P>
      <Ex name="gpu/two-gpus.fails" />
      <H2>A device that isn&apos;t there</H2>
      <P>
        A number written in the code that names no device stops the program at its start, before any of its code runs,
        with exit code 1 and a message naming the devices the machine has. A number worked out while running is a
        panic instead:
      </P>
      <Files name="gpu/missing-device" first={["src/main.kav"]} />
      <H2>One big map across several GPUs</H2>
      <P>
        A big <C>map</C> is cut into parts, one for each GPU, as an <C>on cores</C> loop is cut across cores. It
        happens on its own, when all of these hold:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The code chose no device: no <C>on:</C>, <C>gpu.on</C>, <C>on gpu(n)</C> or <C>gpu(n) fn</C>, and none named by <C>KAVACH_GPU</C> or <C>[run] gpu</C>. A choice sends the work there whole.</li>
        <li>The list is in main memory. A list already in one GPU&apos;s memory is worked on there.</li>
        <li>Two or more GPUs can take the work. A GPU still opening doesn&apos;t hold it up: it opens meanwhile and takes parts of later work.</li>
        <li>A program ends only once no GPU is still opening, waiting at most 10 seconds. Ending while a GPU driver is still opening a device could leave the program hanging. So a short program may end up to one GPU&apos;s opening time later. A GPU still opening after those 10 seconds is left behind, and the program ends at once.</li>
        <li>The work is big enough to pay for moving the data: about a second of the CPU&apos;s time, with enough work for each item moved. Once each GPU has done some work, its measured speed decides whether a split ends sooner. On the <SrcRef file="benchmarks/gpu/README.md" label="benchmark laptop" />, the slower GPU inside the processor didn&apos;t help: after one split, the fast one worked alone.</li>
      </ul>
      <P>
        The best GPU takes the first items, the next GPU the next ones, each part as long as that GPU&apos;s speed. The
        parts run at once, and their results come back as one list, in order. That list is in main memory: it doesn&apos;t
        stay on a GPU for a later <C>map</C>. The results are exactly what one GPU, or
        the CPU, gives: each item is worked out by the same <C>gpu fn</C>, on its own. A GPU that fails during its part
        hands it to the next one, or to the CPU.
      </P>
      <P>
        <C>KAVACH_PAR_LOG=1</C> notes each split, with each GPU&apos;s items:{" "}
        <C>kavach: a map of 4096 items split across GPUs: 0 (2048), 1 (2048)</C>. For tests and comparisons,{" "}
        <C>KAVACH_GPU_SPLIT=on</C> splits every <C>map</C> that may split, at any size, and <C>off</C> never splits.
      </P>
      <SrcRef file="docs/decisions/0144-one-map-across-gpus.md" label="decision 0144 · one map across GPUs" />
      <H2>A lost device&apos;s memory is gone</H2>
      <P>
        A list the CPU has a copy of is sent again, to whichever device works on it next. A list whose items were only
        on the lost GPU, as a <C>map</C> or <C>gpu.run</C> left them, can&apos;t be read: reading it, or giving it to
        more GPU work, is a panic naming the loss. So a program keeps the data it made such a list from, and makes it
        again when it sees <C>GpuError.Lost</C>, as it makes its{" "}
        <Link href="/docs/standard-library/gpu-screens/a-lost-gpu/">screens and textures</Link> again.
      </P>
      <P>
        Here <C>KAVACH_FAKE_GPU_LOSS=1</C> loses the GPU at the program&apos;s first frame, and <C>KAVACH_GPU=on</C>{" "}
        keeps the small <C>map</C> on the GPU. The interpreter runs GPU <C>map</C>s on the CPU, where no list is only on
        a GPU, so this runs as a native program:
      </P>
      <CodeBlock code={lostList.files[0].code} file="src/main.kav" />
      <Terminal session={lostList.output ?? ""} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/15-gpu/06-choosing-a-gpu.md" line={75} label="spec 15.6 · a lost device's memory" />
        <SrcRef file="runtime/gpu/src/lost.rs" line={20} symbol="LIST_LOST" label="the panic" />
        <SrcRef file="runtime/gpu/src/devices.rs" line={109} label="opened again" />
      </div>
      <H2>With no code change</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <C>KAVACH_GPU</C> at launch takes a maker&apos;s name (<C>nvidia</C>, <C>amd</C>, <C>intel</C>, <C>apple</C>,{" "}
          <C>qualcomm</C>, <C>arm</C> or <C>microsoft</C>: the best device of that maker), a device&apos;s number (
          <C>KAVACH_GPU=1</C>), a kind, or <C>cpu</C>. The kinds are <C>software</C>, the first software GPU, and{" "}
          <C>low-power</C>, the best GPU inside the processor, or the system&apos;s choice on a machine with none. The code&apos;s own choices still win, except <C>cpu</C>, which keeps
          every GPU <C>map</C> on the CPU.
        </li>
        <li><C>[run] gpu</C> in <C>kavach.toml</C> takes the same devices, kinds and <C>cpu</C> for a project (<C>gpu = &quot;low-power&quot;</C>), or <C>&quot;auto&quot;</C>, the default. <C>KAVACH_GPU</C> at launch wins. See <Link href="/docs/speed/gpu/cpu-or-gpu/">CPU or GPU</Link>.</li>
        <li><C>on</C> and <C>check</C> are for debugging one run, so <C>[run] gpu</C> refuses them, as the project below shows.</li>
        <li>Drawing uses the program&apos;s GPU: the one these name, or else the best one.</li>
        <li>
          <strong className="text-ink">Drawing doesn&apos;t wait for the whole list.</strong> The GPU interfaces are
          listed in a fixed order, Vulkan first. With no device named, a program&apos;s first screen or canvas opens
          the first discrete GPU Vulkan lists as soon as Vulkan has listed it. The other interfaces are listed when
          other GPU work, <C>gpu.devices()</C> or <C>system.gpus()</C> first needs them. The numbers are the same as
          when everything is listed first; only the first frame comes sooner (about 0.3 s on a Windows laptop). See{" "}
          <SrcRef file="runtime/gpu/src/first.rs" line={44} label="first.rs" />.
        </li>
        <li>
          <C>KAVACH_PAR_LOG=1</C> notes each device when it opens, each device skipped, with why, and a listing given
          up at its limit: <C>kavach: listing the GPUs took over 10 s: going on with none</C>.
        </li>
      </ul>
      <Files name="gpu/settings-check.fails" first={["kavach.toml"]} outcome="refused" />
      <Note>
        To test code that chooses, <C>KAVACH_FAKE_GPUS</C> replaces the machine&apos;s list with one of its own. Work
        sent to a made-up device the machine has no GPU of that name for is skipped as a device that fails, so it runs
        on the next device, or the CPU. See <Link href="/docs/standard-library/the-machine/">The Machine</Link>.
        GPUs of one kind keep the system&apos;s order: the GPU interface Kavach uses doesn&apos;t report a device&apos;s
        memory, so they aren&apos;t ranked by it. Not built yet: a matrix product split across GPUs.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/15-gpu/06-choosing-a-gpu.md" label="spec 15.6 · choosing a GPU" />
        <SrcRef file="docs/decisions/0139-choosing-gpus.md" label="decision 0139" />
        <SrcRef file="stdlib/gpu/devices.kav" line={61} symbol="fn devices" />
        <SrcRef file="stdlib/gpu/devices.kav" line={51} symbol="type GpuDevice" />
        <SrcRef file="compiler/checker/src/gpu_choice.rs" label="the checker's GPU choices" />
        <SrcRef file={`${TESTS}/gpu-on-gives-the-same-values.kav`} label="the same values, tested" />
        <SrcRef file={`${TESTS}/gpu-map-needs-no-capability.kav`} label="no choice, no capability, tested" />
        <SrcRef file={`${TESTS}/gpu-choosing-needs-uses-gpu.kav`} label="uses Gpu, tested" />
        <SrcRef file={`${TESTS}/gpu-missing-device-stops-at-start.kav`} label="a missing device, tested" />
        <SrcRef file={`${TESTS}/gpu-choosing-a-missing-device-panics.kav`} label="worked out while running, tested" />
        <SrcRef file={`${TESTS}/gpu-one-map-runs-on-one-gpu.kav`} label="one map, one GPU, tested" />
      </div>
    </>
  ),
};
