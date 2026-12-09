import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Accessibility ----------
//
// Spec 14.22.8: a window tells screen readers what is in it, as a tree
// of AccessNode records, and their actions come as Event.AccessAction.
// The program opens a real window, so its sample is .shown.

const FILE = "14-standard-library/22-window/08-accessibility.md";
const TESTS = "tests/conformance/14-standard-library";
const STD = "stdlib/window/access.kav";
const RT = "runtime/window/src";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const accessibilityDoc: LessonDoc = {
  lead: "A screen reader reads a window aloud to a person who can't see it, and acts in it for them. win.set_accessibility(tree) tells it what is in the window, as a tree of parts, and its clicks come as AccessAction events.",
  simple: <>A screen reader is a program that reads the screen aloud. It can read a button the system drew, but a window your program draws itself is just one picture to it. So the program tells it: here is a heading, here is a text box, here is a Save button.</>,
  minutes: 5,
  before: ["standard-library/windows/windows-for-applications"],
  body: (
    <>
      <P>
        Narrator, NVDA, Orca and VoiceOver know only what the program tells them. A window drawn with{" "}
        <Link href="/docs/standard-library/gpu-screens/">std.gpu</Link> or{" "}
        <Link href="/docs/standard-library/windows/pixels-without-a-gpu/">present</Link> is one picture to them. So the
        program gives a tree of nodes, each a part a person can read or use. Here a notes window has a heading, the note
        and a Save button, and a screen reader can press Save:
      </P>
      <Ex name="window/accessibility.shown" />
      <Note>
        This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.
      </Note>
      <H2>The methods</H2>
      <P>Each is a method of the window from <C>std.window</C>, and each needs <C>Window</C>:</P>
      <ModuleTable file={FILE} number="14.22.8" first="Method" />
      <H2>A node</H2>
      <P><C>AccessNode</C> is a record. Only <C>id</C> and <C>role</C> have no default:</P>
      <ModuleTable file={FILE} number="14.22.8" first="Field" />
      <P>
        <C>AccessRole</C> is a union of the common parts: <C>Window</C>, <C>Group</C>, <C>Dialog</C>, <C>Button</C>,{" "}
        <C>CheckBox</C>, <C>RadioButton</C>, <C>Switch</C>, <C>Link</C>, <C>TextInput</C> (one line),{" "}
        <C>TextArea</C> (many lines), <C>Label</C>, <C>Heading</C>, <C>Image</C>, <C>List</C>, <C>ListItem</C>,{" "}
        <C>ComboBox</C>, <C>Slider</C>, <C>ProgressBar</C>, <C>Menu</C>, <C>MenuItem</C>, <C>TabList</C>,{" "}
        <C>Tab</C> and <C>Toolbar</C>. A <C>Group</C> holds other parts and is read as one, as a panel or a form is.
      </P>
      <P><C>AccessState</C> says what is true of a part now:</P>
      <ModuleTable file={FILE} number="14.22.8" first="`AccessState`" />
      <H2>What a screen reader asks</H2>
      <ModuleTable file={FILE} number="14.22.8" first="`Event`" />
      <P>Which actions a node is offered follows from its role and states. A <C>Disabled</C> node is offered none:</P>
      <ModuleTable file={FILE} number="14.22.8" first="`action`" />
      <P>
        The program answers an action as it answers a click, then tells what changed. Only the changed nodes are given
        again, each one whole:
      </P>
      <SpecCode file={FILE} number="14.22.8" text={"Event.AccessAction(id, action) =>"} />
      <H2>The rules</H2>
      <ul className={list}>
        <li><strong className="text-ink">The tree.</strong> The first node of <C>set_accessibility</C> is the root, usually the window itself, with the window&apos;s title as its name. Each <C>id</C> is in the list once. Each child names a node of the tree and has only one parent; the root has none. A tree that breaks a rule is a panic, which names the node. Nodes the root doesn&apos;t reach are left out.</li>
        <li><strong className="text-ink">Changes.</strong> <C>update_accessibility</C> gives a node whole, every field. To add a node, give it and its parent, with the new child in the parent&apos;s <C>children</C>. To take a node away, give its parent without it. Calling it before <C>set_accessibility</C> is a panic. <C>set_accessibility</C> again gives a new tree.</li>
        <li><strong className="text-ink">The keyboard.</strong> At most one node of each call is <C>Focused</C>; two are a panic. A node given <C>Focused</C> takes it from the node that had it. With none, the root has the keyboard.</li>
        <li><C>AccessAction</C> comes without <C>listen_input()</C>, as a screen reader acts for a person who chose it. Check the node and the action, as you check a click: the node may have changed meanwhile.</li>
        <li><C>value</C> is text, read as it is: a <C>Slider</C> or <C>ProgressBar</C> says its number in it.</li>
        <li>On a closed window, <C>set_accessibility</C> and <C>update_accessibility</C> do nothing, and <C>accessibility()</C> gives <C>[]</C>.</li>
      </ul>
      <H2>Where it works</H2>
      <ul className={list}>
        <li>
          The tree goes to the system through AccessKit (decision 0204).{" "}
          <strong className="text-ink">Windows</strong> gives it to UI Automation, so Narrator, NVDA and other screen
          readers read it and act in it. A screen reader that starts later gets the tree the window keeps then. Before{" "}
          <C>set_accessibility</C>, a screen reader sees an empty window.
        </li>
        <li><strong className="text-ink">Linux</strong> and <strong className="text-ink">macOS</strong>: for now the tree is kept and checked, but no screen reader reads it yet, and no <C>AccessAction</C> comes.</li>
        <li>
          Under <C>kavach test</C>, the fake window keeps the tree and checks it, as a real one does.{" "}
          <C>AccessAction</C>s come only when a <C>test</C> block scripts them. See{" "}
          <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.8 · accessibility" />
        <SrcRef file="docs/decisions/0204-accessibility-through-accesskit.md" label="decision 0204" />
        <SrcRef file={STD} line={15} symbol="AccessRole" />
        <SrcRef file={STD} line={23} symbol="AccessNode" />
        <SrcRef file={STD} line={36} symbol="set_accessibility" />
        <SrcRef file={STD} line={45} symbol="update_accessibility" />
        <SrcRef file={`${RT}/access.rs`} line={276} symbol="actions" label="actions offered" />
        <SrcRef file={`${RT}/access_windows.rs`} line={83} symbol="adapter" label="UI Automation on Windows" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-access-tree-is-kept.kav`} label="tree kept, tested" />
        <SrcRef file={`${TESTS}/window-access-broken-tree-panics.kav`} label="broken tree, tested" />
        <SrcRef file={`${TESTS}/window-access-two-focused-panics.kav`} label="two Focused, tested" />
        <SrcRef file={`${TESTS}/window-access-update-before-set-panics.kav`} label="update first, tested" />
        <SrcRef file={`${TESTS}/window-access-actions-are-scripted-events.kav`} label="actions, tested" />
        <SrcRef file={`${TESTS}/window-access-needs-window.kav`} label="needs Window, tested" />
      </div>
      <Note>
        Not yet: tables, trees, tooltips and menu bars as roles, and a slider&apos;s number with its smallest and largest
        value.
      </Note>
    </>
  ),
};
