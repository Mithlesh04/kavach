import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Window state ----------
//
// Spec 14.22.6: minimize, maximize, restore, hide, show and
// request_attention, what state a window is in, and StateChanged. The
// program opens a real window, so its sample is .shown.

const FILE = "14-standard-library/22-window/06-window-state.md";
const TESTS = "tests/conformance/14-standard-library";
const STD = "stdlib/window/state.kav";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const windowStateDoc: LessonDoc = {
  lead: "A window can be minimized, maximized, put back, hidden and shown again. win.state() says which it is now, and a StateChanged event says when that changes, whoever changed it.",
  simple: <>The three small buttons at the top right of most windows put the window away, make it fill the screen, or close it. A program that draws its own title bar needs those buttons too. These methods press them for it.</>,
  minutes: 4,
  before: ["standard-library/windows/windows-for-applications"],
  body: (
    <>
      <P>
        A program that draws its own title bar (<Link href="/docs/standard-library/windows/windows-for-applications/#borderless-windows">borderless windows</Link>)
        gives it the buttons the system&apos;s title bar has. Here the right end of the title bar has three: minimize,
        maximize or restore, and close. The rest of the bar moves the window:
      </P>
      <Ex name="window/window-state.shown" />
      <Note>
        This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.
      </Note>
      <H2>The methods</H2>
      <P>Each one is a method of the window from <C>std.window</C>, and each needs <C>Window</C>:</P>
      <ModuleTable file={FILE} number="14.22.6" first="Method" />
      <H2>The states</H2>
      <P><C>win.state()</C> gives a <C>WindowState</C>, a union of four:</P>
      <ModuleTable file={FILE} number="14.22.6" first="`WindowState`" />
      <ul className={list}>
        <li>A minimized window is <C>Minimized</C>, whatever it was before. A window in full screen is <C>Fullscreen</C>, even if it was maximized before.</li>
        <li>So after <C>restore()</C> the state is <C>Normal</C>, after <C>maximize()</C> it is <C>Maximized</C>, and after <C>minimize()</C> it is <C>Minimized</C>.</li>
        <li><C>maximize()</C> and <C>restore()</C> also take the window out of full screen.</li>
        <li>Hidden is not a state. <C>hide()</C> keeps the state as it was, and a hidden window gets no input. <C>show()</C> on a shown window does nothing.</li>
      </ul>
      <H2>When the state changes</H2>
      <P>
        The person can change the state too: through the task bar, a key, or a double click on the title bar of a
        system that does that. A <C>StateChanged</C> event says so, with the new state. Keep the middle button up to
        date from it:
      </P>
      <SpecCode file={FILE} number="14.22.6" text={"Event.StateChanged(state) =>"} />
      <ul className={list}>
        <li><strong className="text-ink">The system makes each change.</strong> Windows makes it at once. Other systems may make it a little later, so <C>state()</C> right after a call may still give the state before it. The <C>StateChanged</C> that follows says when the change came.</li>
        <li>One <C>StateChanged</C> comes for each change, in order. A call that changes nothing, such as <C>restore()</C> on a <C>Normal</C> window, gives none.</li>
        <li>A <C>Resized</C> usually comes too, as a maximized or restored window has another size. On Windows, a minimized window&apos;s inside is <C>(0, 0)</C>.</li>
        <li><C>StateChanged</C> comes without <C>listen_input()</C>, as <C>Resized</C> does.</li>
        <li>On a closed window, the methods do nothing, and <C>state()</C> gives <C>Normal</C>.</li>
      </ul>
      <H2>Where it works</H2>
      <ul className={list}>
        <li>
          <strong className="text-ink">Wayland</strong> doesn&apos;t tell a program that its window is minimized: there,{" "}
          <C>state()</C> never gives <C>Minimized</C>, and no <C>StateChanged</C> comes for it. Wayland can&apos;t hide a
          window either, so <C>hide</C> and <C>show</C> do nothing there. <C>request_attention</C> needs a compositor with
          the <C>xdg_activation</C> protocol; on others, it does nothing.
        </li>
        <li>
          Under <C>kavach test</C>, the fake window keeps the state as Windows does: each method changes it at once,
          with a <C>StateChanged</C>. Its size changes only in and out of full screen. <C>hide</C>, <C>show</C> and{" "}
          <C>request_attention</C> show nothing. A scripted <C>StateChanged</C> sets what <C>state()</C> reads. See{" "}
          <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.6 · window state" />
        <SrcRef file={STD} line={17} symbol="WindowState" />
        <SrcRef file={STD} line={21} symbol="minimize" />
        <SrcRef file={STD} line={53} symbol="state" />
        <SrcRef file="runtime/window/src/settings.rs" line={139} symbol="apply" label="asked of the system" />
        <SrcRef file="runtime/window/src/events.rs" line={172} symbol="state_seen" label="StateChanged" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-state-follows-each-call.kav`} label="each call, tested" />
        <SrcRef file={`${TESTS}/window-state-changes-come-in-order.kav`} label="in order, tested" />
        <SrcRef file={`${TESTS}/window-state-calls-on-a-closed-window-do-nothing.kav`} label="closed window, tested" />
        <SrcRef file={`${TESTS}/window-state-scripted-change-is-what-state-reads.kav`} label="scripted, tested" />
        <SrcRef file={`${TESTS}/window-state-needs-window.kav`} label="needs Window, tested" />
      </div>
      <Note>
        Not yet: a task bar button&apos;s progress and badge, and an event when the system shuts down or the person
        logs off.
      </Note>
    </>
  ),
};
