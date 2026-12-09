import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Dragging out ----------
//
// Spec 14.22.7: win.start_drag_out(files, text) hands files and text to
// the system's drag, and says how it ended. The program opens a real
// window, so its sample is .shown.

const FILE = "14-standard-library/22-window/07-dragging-out-and-gestures.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const dragOutDoc: LessonDoc = {
  lead: "win.start_drag_out(files, text) lets a person drag files or text out of a window, onto a folder or into another program, and says how the drag ended.",
  simple: <>You can drag a file from a folder into a program. This is the other way round: the person grabs a file or some text inside your program and drops it on a folder, a mail or another editor.</>,
  minutes: 4,
  before: ["standard-library/windows/windows-for-applications"],
  body: (
    <>
      <P>
        Files dropped <em>onto</em> a window come as{" "}
        <Link href="/docs/standard-library/windows/windows-for-applications/#dropped-files">FileDropped</Link> events.
        This is the other side: the program hands what is dragged to the system, and the system carries it to wherever
        the person lets go. A drag starts as the left button goes down and the pointer moves a little, so a click stays
        a click:
      </P>
      <Ex name="window/drag-out.shown" />
      <Note>
        This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.
      </Note>
      <ModuleTable file={FILE} number="14.22.7" first="Method" />
      <H2>How it ended</H2>
      <P><C>start_drag_out</C> gives a <C>DragOutcome</C>, a union of four. A drag given up is no failure, so it is not an error:</P>
      <ModuleTable file={FILE} number="14.22.7" first="`DragOutcome`" />
      <P>Selected text is dragged the same way. When the other program moved it, remove it, as a cut does:</P>
      <SpecCode file={FILE} number="14.22.7" text={"win.start_drag_out(text: editor.selected())"} />
      <H2>The rules</H2>
      <ul className={list}>
        <li><strong className="text-ink">Call it while the left button is held</strong>, after its <C>MouseButton</C> event came, as <C>start_drag()</C>. The system follows the pointer from there. With no mouse button held, nothing starts, and it gives <C>Cancelled</C>.</li>
        <li><C>files</C> are paths. A relative one is taken from the program&apos;s current folder. The files aren&apos;t read or checked: the program that takes them reads them with its own rights.</li>
        <li>With files and text both, the program the person drops on takes what it understands: a file manager the files, an editor the text.</li>
        <li><strong className="text-ink">Files are only copied.</strong> The drag offers a copy, never a move, so a file manager never takes away a file the program keeps. Text may be copied or moved: the program dropped on, and the keys the person holds, choose.</li>
        <li>The calling task waits until the drag ends. The window&apos;s events still come in meanwhile, and <C>events()</C> gives them after it.</li>
        <li>With no files and no text, or on a closed window, nothing starts, and it gives <C>Cancelled</C>.</li>
        <li>It needs <C>Window</C>, as <C>start_drag()</C> does. It needs no <C>Clipboard</C>: the person carries what is dragged to the other program themselves.</li>
      </ul>
      <H2>Where it works</H2>
      <ul className={list}>
        <li>
          <strong className="text-ink">Not on any system yet:</strong> every system gives <C>Unavailable</C> for now.{" "}
          <strong className="text-ink">Windows</strong> comes first, once the way its drag is made is chosen (decision
          0200). <strong className="text-ink">Linux</strong> and <strong className="text-ink">macOS</strong> come later.
        </li>
        <li>
          Under <C>kavach test</C>, the fake window gives <C>Cancelled</C>, as no one drops: a test never drags to the
          machine&apos;s other programs. See <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.
        </li>
        <li>Not yet: a picture of its own under the pointer while dragging, other kinds of data (pictures, links, HTML), and where the drop happened.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.7 · dragging out" />
        <SrcRef file="docs/decisions/0200-dragging-data-out.md" label="decision 0200 (proposed)" />
        <SrcRef file="stdlib/window/drag.kav" line={16} symbol="DragOutcome" />
        <SrcRef file="stdlib/window/drag.kav" line={22} symbol="start_drag_out" />
        <SrcRef file="runtime/window/src/drag.rs" line={20} symbol="drag_out" label="handed to the system" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-drag-out-outcome-kinds.kav`} label="outcomes, tested" />
        <SrcRef file={`${TESTS}/window-drag-out-fake-gives-cancelled.kav`} label="fake, tested" />
        <SrcRef file={`${TESTS}/window-drag-out-needs-window.kav`} label="needs Window, tested" />
      </div>
    </>
  ),
};
