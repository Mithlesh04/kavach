import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { specBlockWith } from "@/lib/spec-tables";
import { H2, P, SpecCode } from "./parts";

// ---------- The kavach Command › watch and hot ----------

const CLI = "10-modules-and-packages/05-command-line.md";
const shown = (text: string) => specBlockWith(CLI, "10.5", text);

export const watchDoc: LessonDoc = {
  lead: "kavach run --watch runs a program again each time a file it uses changes; --hot swaps in changed functions while it runs, in the interpreter or in native code. Each time, it says why.",
  simple: <>Like a cook who tastes the soup again each time an ingredient changes, <C>--watch</C> runs your program again when you save. <C>--hot</C> is a cook who changes the recipe without throwing the soup away: the program goes on, keeping what it has.</>,
  minutes: 4,
  before: ["tools/the-kavach-command/run"],
  body: (
    <>
      <H2>--watch: run again on every change</H2>
      <P>
        <C>kavach run --watch</C> looks, a few times a second, at the project&apos;s <C>src/</C> folder (or the folder
        of the one file given), its <C>kavach.toml</C>, the files the program{" "}
        <Link href="/docs/tools/embedded-files/">embeds</Link>, and the files it reads while it runs. When one changes,
        it stops the running program, says why, and starts it again:
      </P>
      <Terminal session={shown("src/orders.kav changed")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A program that ended waits for the next change. Ctrl+C stops the watch.</li>
        <li>It is for working on a program, not for running one in production.</li>
      </ul>
      <H2>--hot: keep the values</H2>
      <P>
        <C>kavach run --hot</C> runs the program. When a <C>.kav</C> file changes, it checks the
        program again and swaps in its new functions without stopping it, keeping every value it has. A game keeps its
        level, its player and its window while you change how it moves:
      </P>
      <Terminal session={shown("kavach run --hot game.kav")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each call made after the change runs the new code. A loop in <C>main</C> that calls <C>update(state)</C> each frame runs the new <C>update</C> from the next frame on.</li>
        <li>Only function bodies may change, and a record type&apos;s fields (below). A change to a type, a function&apos;s parameters or result, an agent, a capability, a <C>use</C> or the standard modules the program uses can&apos;t keep the values, so the program runs again from its start. The message names the first thing that changed, as the second line above does, and adds &quot;and 2 more&quot; when there are more.</li>
        <li>A change to a file the program embeds or reads runs it again from its start too, as values made from the old contents may be kept: <C>-- running again: assets/logo.png changed</C>.</li>
        <li>A change with errors is shown, and the program goes on with the code it had: <C>-- game.kav changed and has errors: the program goes on as it was</C>.</li>
        <li>Tasks already running go on with their code; tasks started later run the new code.</li>
        <li>A changed <C>gpu fn</C> body rebuilds the pipelines that use it, at their next draw. Nothing else starts again: the windows, canvases and textures stay, and the next frame draws with the new shader.</li>
      </ul>
      <H2>When a record&apos;s fields change</H2>
      <P>
        A record type&apos;s fields may change, and the values stay. Fields are matched by name. A field added with a
        default is in every value of the type the program has, holding its default; a removed field is gone from them;
        moved fields take their new order:
      </P>
      <SpecCode file={CLI} number="10.5" text="hp: Int = 100" name="game.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Anything else about the type runs the program again from its start: a field&apos;s type, an invariant, a method&apos;s signature, a union&apos;s variants, or a field added with no default, as the values have nothing to put there. The message says so: <C>added the field `shield` to `Player` with no default</C>.</li>
        <li>Code already running, such as the loop in <C>main</C>, still uses the fields it was written with. When it reads or sets a field the change removed, the program runs again: <C>removed the field `speed` of `Player`, which running code uses</C>.</li>
      </ul>
      <H2>--hot --native: running hot in native code</H2>
      <P>
        <C>kavach run --hot --native</C> runs hot in native code, as <C>kavach run --native</C> does, for a program
        that <Link href="/docs/other-languages/calling-c/">calls C</Link>, which the interpreter can&apos;t.
        Everything above holds, with the same messages:
      </P>
      <Terminal session={shown("kavach run --hot --native game.kav")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each changed function is compiled again, and each call made after the change runs its new code. A lambda made before the change goes on as it was; a call it makes runs the newest code.</li>
        <li>The C libraries the program loaded stay loaded, with their state: a physics world made in C is the same world after the change. A change that uses a package&apos;s C function or variable the program didn&apos;t use before runs it again: <C>-- running again: game.kav uses C it didn&apos;t use before</C>.</li>
        <li>A change whose bodies make a kind of value the program didn&apos;t make before, such as its first <C>[Point]</C>, runs it again too: <C>-- running again: game.kav changed the kinds of values it makes</C>.</li>
        <li>A change with the first <Link href="/docs/concurrency/how-tasks-run/"><C>spawn cores</C></Link> the program can reach runs it again, as only a program&apos;s start can make the workers ready: <C>-- running again: game.kav spawns its first task on every core</C>.</li>
        <li>A record type&apos;s fields changing runs it again from its start, naming the type: native code places each field where it was compiled to find it.</li>
        <li>Functions are called through a table, with no inlining between them, so it runs a little slower than <C>kavach run --native</C>.</li>
      </ul>
      <H2>Files a program reads</H2>
      <P>
        An app reads its images, fonts and styles when it runs, so <C>--watch</C> and <C>--hot</C> watch them too,
        with nothing to set up. Each file the program reads with <C>std.fs</C> (<C>fs.read_text</C>,{" "}
        <C>fs.read_bytes</C>, <C>fs.map</C>, <C>fs.lines</C>, <C>fs.chunks</C>:{" "}
        <Link href="/docs/standard-library/files/reading/">Reading files</Link>) is watched from the moment it is read:
      </P>
      <SpecCode file={CLI} number="10.5" text="image.decode(" name="src/main.kav" />
      <Terminal session={shown("200 × 80")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Only files inside the project:</strong> under the folder with its <C>kavach.toml</C>, or the one file&apos;s folder. A system font or a file in your home folder isn&apos;t watched.</li>
        <li><strong className="text-ink">Not a file the program writes.</strong> A file it writes, appends to, moves, copies onto or removes while it runs is its own, and isn&apos;t watched, before or after the write. An app that saves its settings doesn&apos;t run itself again.</li>
        <li><strong className="text-ink">In both engines.</strong> <C>kavach run --watch --native</C> follows the files a program reads in native code as the interpreter does. A program built with <C>kavach build</C> notes nothing: only a program that <C>kavach run --watch</C> starts is followed.</li>
      </ul>
      <P>
        A file in a folder the program watches itself with{" "}
        <Link href="/docs/standard-library/files/watching-for-changes/">fs.watch</Link> is the program&apos;s to
        handle. So a program running hot keeps its values while an asset changes by reading it again itself:
      </P>
      <SpecCode file={CLI} number="10.5" text="changes.poll()" />
      <H2>Each run says why</H2>
      <P>
        Every message names the files that changed, from the project&apos;s root (or the one file&apos;s folder), with{" "}
        <C>/</C> on every system: <C>src/orders.kav</C>, <C>assets/logo.png</C>. Several files changed at once are
        listed together: <C>-- running again: src/a.kav and assets/b.png changed</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${CLI}`} label="spec 10.5 · --watch and --hot" />
        <SrcRef file="docs/decisions/0158-watching-the-files-a-program-reads.md" label="decision 0158" />
        <SrcRef file="tools/cli/src/watch.rs" line={24} symbol="watch" label="--watch" />
        <SrcRef file="tools/cli/src/watch.rs" line={112} symbol="hot" label="--hot" />
        <SrcRef file="tools/cli/tests/watch_files.rs" line={106} symbol="a_file_the_program_read_runs_it_again_and_says_so" label="a file read, tested" />
        <SrcRef file="tools/cli/tests/watch_files.rs" line={111} symbol="a_file_a_native_program_read_runs_it_again_and_says_so" label="in native code, tested" />
        <SrcRef file="runtime/core/src/reads.rs" line={54} symbol="noted" label="both engines note their reads" />
        <SrcRef file="tools/cli/tests/watch_files.rs" line={134} symbol="an_embedded_file_runs_a_hot_program_again_and_says_so" label="an embedded file under --hot, tested" />
        <SrcRef file="tools/cli/tests/hot.rs" line={134} symbol="a_changed_function_is_swapped_in_keeping_values" label="--hot, both engines, tested" />
        <SrcRef file="docs/decisions/0211-native-hot-reload.md" label="decision 0211 · native" />
        <SrcRef file="tools/cli/src/hot_native.rs" line={31} symbol="hot_native" label="--hot --native" />
        <SrcRef file="tools/cli/tests/hot.rs" line={216} symbol="a_packages_c_keeps_its_state_across_a_swap" label="C keeps its state, tested" />
        <SrcRef file="docs/decisions/0212-hot-reload-when-fields-change.md" label="decision 0212 · fields" />
        <SrcRef file="compiler/interp/src/hot_fields.rs" line={24} symbol="pub(crate) struct Fields" label="fields that change" />
        <SrcRef file="tools/cli/tests/hot.rs" line={338} symbol="a_records_fields_change_keeping_its_values" label="fields, tested" />
        <SrcRef file="tools/cli/tests/hot.rs" line={256} symbol="a_changed_gpu_fn_rebuilds_its_pipeline_and_nothing_else" label="a gpu fn, tested" />
      </div>
    </>
  ),
};
