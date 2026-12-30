import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specBlockWith } from "@/lib/spec-tables";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Files ----------

export const filesDoc: LessonDoc = {
  lead: "std.fs reads and writes files and folders. Paths are text, relative to the folder the program runs in.",
  simple: <>Files are like papers kept in folders on your computer. With <C>std.fs</C>, a program can read a paper, write a new one, or make folders, so its work is still there after it stops.</>,
  minutes: 5,
  before: ["errors/errors", "basics/for-loop"],
  body: (
    <>
      <Ex name="files/sub-write-read" />
      <H2>Every function</H2>
      <ModuleTable file="03-fs.md" number="14.3" first="Function" />
      <H2>When it fails</H2>
      <P>
        A file operation can fail: the file isn&apos;t there, or you may not read it. It then gives an{" "}
        <C>FsError</C>. Match on it to handle each case:
      </P>
      <Ex name="files/sub-missing" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>NotFound(path)</C>: nothing is at <C>path</C>.</li>
        <li><C>Denied(path)</C>: the program may not do it there.</li>
        <li><C>IsFolder(path)</C>: <C>path</C> is a folder where a file was wanted, as when reading a folder as text.</li>
        <li><C>NotEmpty(path)</C>: <C>fs.remove</C> of a folder that still holds something. <C>fs.remove_all</C> removes it all.</li>
        <li><C>NotText(path)</C>: the file isn&apos;t UTF-8 text, from <C>fs.read_text</C> or <C>fs.lines</C>. <C>fs.read_bytes</C> still reads it.</li>
        <li><C>Failed(path, reason)</C>: anything else, with the system&apos;s reason.</li>
      </ul>
      <P>Each one, made on purpose in a folder of its own:</P>
      <Ex name="files/errors" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" label="spec 14.3 · FsError" />
        <SrcRef file="tests/conformance/14-standard-library/fs-errors-name-folders.kav" label="folders, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-read-text-refuses-text-that-is-not-utf8.kav" label="not text, tested" />
      </div>
      <Note>
        Reading or writing files needs the <C>Fs</C> capability. A <C>pub</C> function says so with{" "}
        <C>uses Fs</C>, or only <C>uses Fs.read</C>: see <Link href="/docs/agents/capabilities/narrower-file-access/">Narrower file access</Link>.
      </Note>
      <H2>What the machine does</H2>
      <P>
        A file&apos;s bytes pass through the operating system on their way to and from the disk. Step through a write,
        a whole read, and the two readers:
      </P>
      <Explainer id="file-io" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="runtime/core/src/files.rs" line={50} symbol="through_temp" />
        <SrcRef file="runtime/native/src/rt_std.rs" line={197} symbol="FsReadText" />
        <SrcRef file="runtime/native/src/rt_files.rs" line={176} symbol="pub fn open" />
        <SrcRef file="runtime/native/src/rt_files.rs" line={22} symbol="READ_AHEAD" />
      </div>
      <P>
        In a program with tasks, most of these calls are waits: each runs on a small pool of threads while the other
        tasks take their turns, so a slow disk holds up only the task that reads it. Streamed reads,{" "}
        <C>fs.map</C> and a writer&apos;s <C>write</C> keep the turn. See{" "}
        <Link href="/docs/concurrency/taking-turns/#file-calls-are-waits-too">File calls are waits too</Link>.{" "}
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" line={31} label="spec 14.3 · which calls wait" />
      </P>
    </>
  ),
  tryIt: {
    task: <>Write <C>hello.txt</C> with the text <C>Bonjour</C>, read it back and print it.</>,
    answer: <P><C>try fs.write_text(&quot;hello.txt&quot;, &quot;Bonjour&quot;)</C>, then <C>print(try fs.read_text(&quot;hello.txt&quot;))</C>, in a <C>main</C> marked <C>! Error</C>.</P>,
  },
  quiz: [
    {
      type: "choice",
      prompt: <>The power goes off while <C>fs.write_text</C> is replacing a file. What is in the file afterwards?</>,
      options: ["Either all of the old text or all of the new, never half", "Half of the new text", "Nothing: the file is empty"],
      answer: 0,
      explain: "write_text writes a temporary file and then renames it, so a crash never leaves half a file.",
    },
  ],
};

export const readingDoc: LessonDoc = {
  lead: "fs.read_text reads a whole file; fs.lines reads it one line at a time, for files of any size.",
  simple: <>Reading a whole file is like reading a whole letter at once. For a very long file, read it one line at a time, like a book page by page, so the program never has to hold all of it at once.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="files/sub-lines" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>fs.lines</C> keeps only the line being looked at in memory, so a file of many gigabytes is fine.</li>
        <li>Lines come without their ending, <C>\n</C> or <C>\r\n</C>.</li>
        <li>A read that fails halfway goes to the <C>try</C> in the loop&apos;s header, so half a file is never taken for a whole one.</li>
      </ul>
      <P>Files that aren&apos;t text are read as <C>Bytes</C>, whole or in pieces:</P>
      <Ex name="files/bytes" />
      <H2>Big pieces are read ahead</H2>
      <P>
        <C>fs.chunks</C> keeps only the piece being looked at in memory. With pieces of 1 MB or more, the next piece is
        in memory too: a native program reads it on a helper thread while the loop works on this one, so the disk and
        the work overlap. There is nothing to write. The interpreter, plain <C>kavach run</C>, doesn&apos;t do this.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The file&apos;s bytes and the order of the pieces stay the same, and an error comes at the same point of the loop.</li>
        <li>A change the program makes to the file during the loop may not show in the piece after.</li>
      </ul>
      <P>
        What it gains is measured on <Link href="/docs/speed/gpu/can-i-use-it-on-the-gpu/">Can I use it on the GPU?</Link>.
      </P>
      <H2>Mapping a file</H2>
      <P>
        <C>fs.map(path)</C> gives a file&apos;s contents as <C>Bytes</C> without reading them first. The system maps
        the file into the program&apos;s memory and loads each part from the disk when it is first used, so a model&apos;s
        weights or a recording of several gigabytes is ready at once, and a part never used is never read:
      </P>
      <Ex name="files/map" />
      <P>
        The result is ordinary <C>Bytes</C>: every method works on it, and a slice of it is a copy. But it is not quite
        a value, so only code that asks for a mapping gets one. <C>fs.read_bytes</C> never maps.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Another program&apos;s writes can show through</strong> while you hold the <C>Bytes</C>. A change can make what you read wrong, but never makes a value broken: <C>text()</C> checks the bytes it copies, so it gives valid text or <C>none</C>. Map only files nobody changes meanwhile, such as a finished download or a model file.</li>
        <li><strong className="text-ink">A file made shorter can end the program</strong> on Linux and macOS, when it reads past the new end, with no panic message. Windows refuses to shorten a mapped file instead.</li>
        <li><strong className="text-ink">Replacing the file is safe:</strong> <C>fs.write_bytes</C> writes a new file and renames it, so <C>Bytes</C> mapped before keep the old contents.</li>
        <li>The interpreter and <C>kavach test</C>&apos;s fake files read the whole file instead: the same bytes, without the sharing.</li>
        <li><C>tensor.view_bytes</C> reads the numbers of mapped <C>Bytes</C> in place, with no copy, and keeps the mapping until its tensor goes. Such a tensor follows the three rules above. See <Link href="/docs/standard-library/tensors/">Tensors</Link>.</li>
      </ul>
      <H2>Part of a file</H2>
      <P>
        <C>fs.map(path, at:, len:)</C> maps only the <C>len</C> bytes from byte <C>at</C>, or from <C>at</C> to the
        end when <C>len</C> is left out. Only that part is mapped, so a block from the middle of a file of gigabytes
        costs only its own memory. It is clamped to the file as a slice is: a part past the end is shorter, or empty,
        never an error.
      </P>
      <Ex name="files/map-part" />
      <H2>Reading at any offset</H2>
      <P>
        <C>fs.open(path)</C> gives a <C>FileReader</C>, which reads any part of a file, in any order.{" "}
        <C>f.read_at(offset, n)</C> gives at most <C>n</C> bytes from byte <C>offset</C>, and with{" "}
        <C>from_end: true</C> the offset counts back from the end. Formats with an index, such as a table at the end
        of a file, read only the parts they need:
      </P>
      <Ex name="files/read-at" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each read says where it starts, so nothing moves between reads, and tasks can share one reader.</li>
        <li>A read is a slice of the file as it is now: past the end it gives fewer bytes, or none, never an error.</li>
        <li>It is the safe sibling of a mapping. When another program makes the file shorter, a read gives fewer bytes, never a crash, and another program&apos;s writes show in the reads after them.</li>
        <li><C>from_end:</C>, not a negative offset: a negative number never counts from the end in Kavach, and the end of a file that grows is not a fixed number.</li>
        <li>A missing file fails with <C>NotFound</C>, a folder with <C>IsFolder</C>. The file is closed when the last holder of the reader lets go.</li>
        <li>It needs <C>Fs.read</C>, and under <C>kavach test</C> the reads come from the fake file system.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/fs/fs.kav" line={81} symbol="pub fn map" />
        <SrcRef file="stdlib/fs/fs.kav" line={89} symbol="pub type FileReader" />
        <SrcRef file="stdlib/fs/fs.kav" line={110} symbol="pub fn open" />
        <SrcRef file="runtime/core/src/files/readers.rs" line={101} symbol="fn read_at" label="the system read" />
        <SrcRef file="tests/conformance/14-standard-library/fs-map-maps-part-of-a-file.kav" label="part of a file, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-read-at-reads-any-part.kav" label="read_at, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-read-at-sees-a-shorter-file.kav" label="a shorter file, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-open-stays-inside-its-folder.kav" label="inside its folder, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-read-at-and-map-use-the-fake-disk-under-test.kav" label="fake disk, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" label="spec 14.3 · files" />
        <SrcRef file="tests/conformance/14-standard-library/big-chunks-read-the-whole-file-in-order.kav" label="big pieces, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-map-gives-the-file-as-bytes.kav" label="fs.map, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-map-of-a-missing-file-or-folder-fails.kav" label="fs.map failing, tested" />
      </div>
    </>
  ),
};

export const writingDoc: LessonDoc = {
  lead: "fs.write_text replaces a file in one step; fs.append_text adds to its end.",
  simple: <>Writing replaces the whole page with new text; appending adds to the end, like a new entry at the bottom of a diary. If the computer crashes while writing, you keep the old text or the new, never half.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="files/append" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>append_text</C> creates the file if needed, then adds to its end: good for logs.</li>
        <li><C>write_text</C> replaces the whole file, atomically: a crash leaves the old text or the new, never half.</li>
        <li><C>fs.write_durable</C> also waits until the data is on the disk, so even a power cut keeps it. Databases build on it.</li>
      </ul>
      <H2>Writes cut short</H2>
      <P>
        <C>write_text</C>, <C>write_bytes</C> and <C>write_durable</C> write a hidden temporary file beside the
        target, <C>.name.kavach-&lt;program&gt;-&lt;n&gt;.tmp</C>, then rename it over the target. A write cut short by a
        crash, a kill or a power cut may leave that file behind. The first of these writes into a folder, in each run,
        removes the ones left there, so a program that crashed cleans up when it runs again:
      </P>
      <Ex name="files/cut-short" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Only names of exactly that form are removed: <C>.notes.txt.tmp</C> stays, and nothing else in the folder is touched.</li>
        <li>A write in progress keeps its temporary file locked, so a write in another program never removes it.</li>
        <li><C>fs.copy</C> and <C>fs.copy_all</C> write each file this way too, so a copy that fails leaves the old file as it was.</li>
      </ul>
      <SrcRef file="tests/conformance/14-standard-library/fs-writes-cut-short-are-cleaned-up.kav" label="cleaned up, tested" />
      <H2>Piece by piece</H2>
      <P>
        <C>fs.create_writer(path)</C> gives a <C>FileWriter</C>, which writes a file as its data comes. A large upload
        or an export is never held in memory whole:
      </P>
      <Ex name="files/writer" />
      <ModuleTable file="03-fs.md" number="14.3" first="Function or method" heading="Writing a file piece by piece" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>After <C>finish</C>, <C>write</C> fails with <C>Failed(path, &quot;finished&quot;)</C>, as the last line shows, and <C>finish</C> gives the same count again.</li>
        <li>Never open a writer on the file you are reading: it is emptied at once. Write another name, then rename it.</li>
        <li>It needs <C>Fs.write</C>, and with <C>uses Fs(&quot;…&quot;)</C> the path must be inside its folders, as for every file operation.</li>
      </ul>
      <P>A writer let go before <C>finish</C> closes its file and deletes it, so an upload cut short leaves nothing behind:</P>
      <Ex name="files/writer-dropped" />
      <P>
        Unlike <C>write_text</C>, the file is written in place, not replaced at once: other programs can see it grow.
        When that matters, write to another name and rename it, as the spec&apos;s example does:
      </P>
      <SpecCode file="14-standard-library/03-fs.md" number="14.3" text={"fn save(pieces"} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" label="spec 14.3 · piece by piece" />
        <SrcRef file="tests/conformance/14-standard-library/files-are-written-piece-by-piece.kav" label="tested" />
        <SrcRef file="stdlib/fs/fs.kav" label="fs.kav" />
      </div>
    </>
  ),
};

export const foldersDoc: LessonDoc = {
  lead: "fs.create_dir makes a folder and its parents; fs.list gives the names in a folder, sorted.",
  simple: <>Folders are like boxes that hold files and other boxes. You can make a box inside boxes that don&apos;t exist yet, in one step, and list the names of what is inside, in sorted order.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="files/folders" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>fs.create_dir</C> makes the missing parents too. A folder already there is no error, so it can run at every start.</li>
        <li><C>fs.list</C> of a file, not a folder, fails with <C>Failed</C>, its reason the system&apos;s.</li>
        <li><C>fs.remove</C> deletes a file or an empty folder, and <C>fs.exists</C> says whether something is there.</li>
        <li>Paths are relative to the folder the program runs in.</li>
      </ul>
      <H2>Copy, rename and remove a whole folder</H2>
      <Ex name="files/move" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>fs.copy</C> copies a file; <C>fs.rename</C> moves or renames a file or a folder.</li>
        <li><C>fs.remove_all</C> deletes a folder with everything in it.</li>
        <li>Under <C>{'uses Fs("folder")'}</C>, both paths of <C>copy</C> and <C>rename</C> must be inside that folder, so a file can&apos;t be carried out of it.</li>
        <li>
          <C>fs.symlink(target, link)</C> makes a symbolic link. Under <C>{'uses Fs("folder")'}</C> both must be inside
          the folder, so a link can&apos;t lead out of it. Windows allows links only in Developer Mode or with
          administrator rights; otherwise it fails with <C>Denied</C>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/fs-info-and-permissions.kav" label="tested" />
        <SrcRef file="tests/conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav" label="both paths inside the folder, tested" />
      </div>
      <H2>When the two paths meet</H2>
      <P>
        <C>fs.copy</C>, <C>fs.copy_all</C> and <C>fs.rename</C> never lose the file they are given. A call that would
        fails, with the same error on every system, and names the path at fault:
      </P>
      <Ex name="files/two-paths" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Two paths are the same file in any spelling, through a link too, and in another case on Windows and macOS.</li>
        <li>A file already at the new path is replaced, as the last call shows. One the program may not write, such as a read-only one, is kept: <C>fs.copy</C> fails with <C>Denied</C>.</li>
        <li>A folder can&apos;t replace a folder that holds something: <C>fs.rename</C> fails with <C>NotEmpty</C>.</li>
        <li>When the new path is a link, <C>fs.copy</C> writes the file it leads to, and <C>fs.rename</C> replaces the link itself.</li>
        <li>Renaming <C>a.txt</C> to <C>A.txt</C> changes the name&apos;s case on every system.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" line={265} symbol="Two paths that meet" label="spec 14.3 · two paths that meet" />
        <SrcRef file="tests/conformance/14-standard-library/fs-copy-onto-itself-fails-and-keeps-the-file.kav" label="onto itself, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-rename-of-a-folder-onto-a-file-fails.kav" label="a folder onto a file, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-errors-name-the-folder-in-the-way.kav" label="a folder in the way, tested" />
      </div>
      <H2>Copying a whole folder</H2>
      <P>
        <C>fs.copy_all(from, to)</C> copies a folder with its files and folders, and theirs. Here <C>backup/site</C>{" "}
        already holds a file, and keeps it:
      </P>
      <Ex name="files/copy-all" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>to</C> and the folders missing under it are made. A file already at a path the copy writes is replaced; everything else in <C>to</C> is kept, so the two folders are merged.</li>
        <li>Each file keeps its permissions, as with <C>fs.copy</C>. Of a file, <C>copy_all</C> copies just that file.</li>
        <li>A link is copied as a link that points where the first one points, never followed. Windows makes one only as <C>fs.symlink</C> does, so elsewhere the copy fails with <C>Denied</C>.</li>
        <li>A <C>to</C> inside <C>from</C> fails before anything is copied, as the last line shows: that copy would never end.</li>
        <li>A copy that fails partway, as on a full disk, leaves what it copied so far. It needs <C>Fs.write</C>, and under <C>{'uses Fs("folder")'}</C> both paths must be inside the folder.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" line={239} label="spec 14.3 · copying a folder" />
        <SrcRef file="compiler/kir/src/rt_op/ops/system.ops" line={312} symbol="fs.copy_all" />
        <SrcRef file="runtime/core/src/copy_all.rs" line={18} symbol="pub fn copy_all" />
        <SrcRef file="tests/conformance/14-standard-library/fs-copy-all-merges-a-folder-into-its-target.kav" label="merged, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-copy-all-copies-links-as-links.kav" label="links, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-copy-all-refuses-a-copy-into-itself.kav" label="into itself, tested" />
      </div>
    </>
  ),
};

export const fileInfoDoc: LessonDoc = {
  lead: "fs.info gives a file's kind, size, time of change, permissions and owner; fs.set_read_only, fs.set_permissions and fs.set_owner change them.",
  simple: <>Every file has a label: is it a file or a folder, how big it is, when it last changed, and who may change it. <C>fs.info</C> reads the label, and two functions change who may write the file.</>,
  minutes: 3,
  before: ["standard-library/files"],
  body: (
    <>
      <Ex name="files/info" />
      <CodeBlock code={specBlockWith("14-standard-library/03-fs.md", "14.3", "pub type FileInfo")} file="std.fs" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>permissions</C> are the Unix bits, written in octal: <C>0o644</C> lets the owner read and write, and everyone else read; <C>0o755</C> lets anyone run the file.</li>
        <li>A mode outside <C>0o0</C> to <C>0o7777</C> fails, as the last line shows.</li>
        <li><strong className="text-ink">On Windows,</strong> files have no Unix bits. <C>permissions</C> is <C>0o444</C> for a read-only file and <C>0o666</C> otherwise (<C>0o555</C> and <C>0o777</C> for a folder), as Go and Rust report them. <C>set_permissions</C> keeps only the owner&apos;s write bit, <C>0o200</C>. A drive that keeps no Unix bits, such as a Windows drive mounted in Linux, keeps only read-only too.</li>
        <li><C>fs.info</C> reads, so it needs <C>Fs.read</C>; the others change files and need <C>Fs.write</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" label="spec 14.3 · file details and permissions" />
        <SrcRef file="tests/conformance/14-standard-library/fs-info-and-permissions.kav" label="tested" />
      </div>
      <H2>Owner and group</H2>
      <P>
        <C>owner</C> and <C>group</C> are Unix&apos;s ids for who owns the file, as <C>ls -n</C> shows them.{" "}
        <C>fs.set_owner(path, owner:, group:)</C> changes them; one left out is kept. It changes who owns a real file,
        so this is the spec&apos;s code, shown and not run:
      </P>
      <SpecCode file="14-standard-library/03-fs.md" number="14.3" text={"fs.set_owner("} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The system decides who may: only an administrator (<C>root</C>) gives a file to another user, and an owner may give their file to a group they are in. A refusal is <C>Denied</C>.</li>
        <li>An id below 0 or above 4294967295 fails with <C>Failed</C>. Like <C>set_permissions</C>, it changes what a link points to, and it needs <C>Fs.write</C>.</li>
        <li><strong className="text-ink">On Windows,</strong> owners aren&apos;t Unix ids, so <C>owner</C> and <C>group</C> are <C>none</C>. <C>set_owner</C> with neither id does nothing; with one, it fails with <C>Failed</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" line={78} label="spec 14.3 · owners and groups" />
        <SrcRef file="stdlib/fs/fs.kav" line={30} symbol="pub owner" />
        <SrcRef file="stdlib/fs/fs.kav" line={54} symbol="pub fn set_owner" />
        <SrcRef file="runtime/core/src/file_info.rs" line={119} symbol="pub fn set_owner" label="the system call" />
        <SrcRef file="tests/conformance/14-standard-library/fs-set-owner-keeps-what-is-left-out.kav" label="left out, kept, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-set-owner-refuses-ids-below-zero.kav" label="ids below 0, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fs-set-owner-needs-fs-write.kav" label="Fs.write, tested" />
      </div>
    </>
  ),
};

// ---------- Command-line Programs ----------

const args = loadProject("cli/args", ["src/main.kav"]);
const parsed = loadProject("cli/parse", ["src/main.kav"]);
const commands = loadProject("cli/commands", ["src/main.kav"]);
const parseForms = loadProject("cli/parse-forms", []);

export const watchDoc: LessonDoc = {
  lead: "fs.watch hears when files change: a game reloads its shaders, a tool rebuilds on save. poll() gives the changes without waiting; next() waits for one.",
  simple: <>Instead of opening a folder again and again to see whether anything is new, you ask to be told. Kavach then gives you each file that was created, changed or removed, as it happens.</>,
  minutes: 3,
  body: (
    <>
      <P>A game loop asks once a frame what changed. It watches a real folder, so it is shown here, not run:</P>
      <SpecCode file="14-standard-library/03-fs.md" number="14.3" text={"fs.watch("} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>fs.watch(path)</C> watches a file, or a folder and everything in it. It fails with <C>NotFound</C> when there is nothing there.</li>
        <li><C>w.poll()</C> gives the changes since the last call, without waiting; <C>w.next()</C> waits for the next one.</li>
        <li>A <C>FileChange</C> is the <C>path</C> that changed and its <C>kind</C>: <C>Created</C>, <C>Changed</C> or <C>Removed</C>. A rename is the old path removed and the new one created.</li>
        <li><C>poll()</C> gives each path once, with the kind of its last change: an editor&apos;s save, written in several steps, is one change.</li>
        <li><C>w.close()</C> stops watching; a watcher stops anyway when nothing holds it.</li>
      </ul>
      <P>Watching reads the file system, so it needs <C>Fs.read</C>, and a <C>pub</C> function says so:</P>
      <Ex name="files/watch-needs-read.fails" />
      <P>
        On the fake file system, which generated tests use and a <C>test</C> block gets with{" "}
        <C>with Fs = fake</C>, a watcher sees no changes: <C>poll()</C> is empty and <C>next()</C> gives{" "}
        <C>none</C> at once, so a test never waits.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/03-fs.md" label="spec 14.3 · watching" />
        <SrcRef file="tests/conformance/14-standard-library/watching-files-needs-fs-read.kav" label="Fs.read, tested" />
        <SrcRef file="tools/cli/tests/watch.rs" label="changes seen, tested" />
        <SrcRef file="docs/decisions/0116-watching-files-through-notify.md" label="decision 0116" />
      </div>
    </>
  ),
};

export const cliDoc: LessonDoc = {
  lead: "A command-line program reads the words typed after its name. cli.args gives them as a list; cli.parse turns them into a record.",
  simple: <>When you type <C>greet Anna Rome</C>, the words after the program&apos;s name are its arguments, like instructions written on an order slip. The program reads them to know what to do.</>,
  minutes: 4,
  before: ["standard-library/files"],
  body: (
    <>
      <CodeBlock code={args.files[0].code} file="src/main.kav" />
      <Terminal session={args.output ?? ""} />
      <P>
        <C>cli.args()</C> gives the arguments without the program&apos;s own name. Reading them needs the{" "}
        <C>Env</C> capability, which <C>main</C> has. Arguments after <C>--</C> go to the program too, without the{" "}
        <C>--</C>, in every way of running it: the last run above is native code.
      </P>
      <H2>Every function</H2>
      <ModuleTable file="06-io-and-cli.md" number="14.6" first="Function" />
      <Note>
        <C>kavach build</C> makes the program an executable of its own, run as <C>./greet Anna Rome</C>, with the
        same arguments.
      </Note>
    </>
  ),
};

export const argumentsDoc: LessonDoc = {
  lead: "Describe the options as a record, and cli.parse reads them, checks their types, and writes the help text for you.",
  simple: <>Think of a form with labelled boxes, such as <C>--limit</C>: you say which boxes exist and what kind of answer each takes. Kavach fills them from what the user typed, and complains if an answer is the wrong kind.</>,
  minutes: 4,
  body: (
    <>
      <CodeBlock code={parsed.files[0].code} file="src/main.kav" />
      <Terminal session={parsed.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A field <C>limit</C> is the option <C>--limit</C>; an <C>_</C> in a name is written <C>-</C>.</li>
        <li>A field with a default may be left out. One without a default, like <C>input</C>, is required.</li>
        <li>A <C>Bool</C> is a flag with no value: <C>--verbose</C>. One with no default is <C>false</C> when its flag isn&apos;t given. The usage shows only its default, <C>(default false)</C>, as it takes no value to give a type for. A <C>Bool?</C> is <C>none</C> when not given, so the program can tell &quot;not given&quot; from <C>--verbose=false</C>.</li>
        <li><C>--help</C> or <C>-h</C>, or a mistake, gives an error whose text is the usage.</li>
      </ul>
      <P>The same program, given its options in other ways:</P>
      <Terminal session={parseForms.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A value may follow its option or be joined to it with <C>=</C>: <C>--limit 5</C> and <C>--limit=5</C> are the same.</li>
        <li>An option given twice keeps the last value.</li>
        <li>A value that doesn&apos;t fit its field&apos;s type gives a <C>CliError</C> that names the option, as the last run shows. So does one out of the type&apos;s range, such as 300 for a <C>UInt8</C> or 7 for an <C>Int&lt;range: 1..=6&gt;</C>.</li>
        <li>A <Link href="/docs/agents/secrets/secret-fields/"><C>secret</C></Link> field is read like any other, and stays secret: the usage shows its default as <C>&lt;secret&gt;</C>, and a value that doesn&apos;t fit isn&apos;t shown.</li>
        <li>Every argument is an option. One that doesn&apos;t start with <C>--</C> is an error: there are no positional arguments.</li>
      </ul>
      <SrcRef file="docs/spec/14-standard-library/06-io-and-cli.md" label="spec 14.6 · parsing arguments" />
    </>
  ),
};

export const commandsDoc: LessonDoc = {
  lead: "Parse into a union, and each case is a command with its own options, like git add and git log.",
  simple: <>Some programs do several different jobs, like a post office with separate counters for letters and parcels. Each command is one counter, with its own form of options.</>,
  minutes: 3,
  body: (
    <>
      <CodeBlock code={commands.files[0].code} file="src/main.kav" />
      <Terminal session={commands.output ?? ""} />
      <P>
        The case <C>AddItem</C> is the command <C>add-item</C>. <C>--help</C> before a command lists every command;
        after one, it shows that command&apos;s options.
      </P>
    </>
  ),
};
