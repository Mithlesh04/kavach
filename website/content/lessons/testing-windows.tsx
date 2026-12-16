import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";

// ---------- Testing › Windows in tests ----------
//
// Spec 11.5 and 11.8: under kavach test, Window and Input are fakes.
// Every sample here runs: generated cases always get the fakes, and each
// test block that opens a window or a dialog says `with Window = fake`.
// The canvas sample opens no window; it draws on the GPU, or returns.
// The tray and accessibility samples are .shown: compiled, not run.
// Menus on the fake are told in prose, with their conformance tests.

const TESTS = "tests/conformance/11-testing";
const FAKE = "runtime/core/src/fake_window.rs";
const MADE_UP = "runtime/core/src/fake_window/generated.rs";
const SCRIPT = "runtime/core/src/fake_window/script.rs";

export const windowsInTestsDoc: LessonDoc = {
  lead: "Under kavach test, windows live in memory and input is made up. A window's loop is tested with no screen, and a test can choose the events its window gets.",
  simple: <>A test can&apos;t wait for a person to press keys. So Kavach plays the person: it makes a pretend window that nobody sees, sends it made-up key presses and clicks, and in the end closes it.</>,
  minutes: 5,
  before: ["errors/testing/fakes", "standard-library/windows"],
  body: (
    <>
      <P>
        <C>Window</C> and <C>Input</C> are faked like files and the network. This editor counts the keys pressed until
        the window closes. The file has no test in it, yet <C>kavach test</C> runs <C>run_editor</C> 200 times:
      </P>
      <Ex name="testing/sub-editor.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>window.open</C> shows nothing. It gives a window in memory of the size asked.</li>
        <li>Its events are made up from the case: resizes, focus, <C>Redraw</C>, moves, dropped files and <C>PreferencesChanged</C>. After <C>listen_input()</C>, also keys, text, the mouse, the wheel, touches and gamepad buttons.</li>
        <li>Each <C>events()</C> gives at least one event. <C>poll()</C> may give none.</li>
        <li>After 0 to 24 events, <C>Closed</C> comes. After it, <C>events()</C> and <C>poll()</C> give <C>[]</C>, as a closed window&apos;s do.</li>
      </ul>
      <P>
        So a loop that ends on <C>Closed</C>, or on no events, always ends. A loop that ignores <C>Closed</C> runs until
        the test&apos;s time budget stops it.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/05-capabilities-are-faked.md" label="spec 11.5 · capabilities are faked" />
        <SrcRef file={FAKE} line={62} symbol="MOST_EVENTS" label="24 events, then Closed" />
        <SrcRef file={FAKE} line={193} symbol="fn events" />
        <SrcRef file={`${TESTS}/window-fake-loops-end.kav`} label="loops end, tested" />
      </div>
      <H2>What the fake window gives</H2>
      <P>
        What a setter sets, a getter reads back, and each change brings the event a real system sends. This test
        block asks for the fake with <C>with Window = fake</C>:
      </P>
      <Ex name="testing/sub-fake-window.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>set_size</C> keeps the size within the window&apos;s smallest and largest, and a <C>Resized</C> follows. <C>set_position</C> gives a <C>Moved</C>, and <C>wake()</C> a <C>Woken</C>.</li>
        <li><C>set_fullscreen(true)</C> gives the monitor&apos;s size, and <C>false</C> the size before.</li>
        <li><C>win.title()</C> and <C>win.cursor()</C> give what the program last set, as on a real window.</li>
        <li>There are two monitors, so a program&apos;s choice of screen is tested too. The main one, <C>&quot;Fake&quot;</C>, is 1920 × 1080 at <C>(0, 0)</C>, at 60 Hz, and its task bar takes the bottom 40 pixels: its <C>work</C> is <C>(x: 0, y: 0, width: 1920, height: 1040)</C>. <C>&quot;Fake 2&quot;</C>, on its right, is 2560 × 1440 at <C>(1920, 0)</C>, at 144 Hz, with no task bar. Windows open on the main one. The window&apos;s scale is 1.</li>
        <li><C>handle()</C> gives <C>system: &quot;&quot;</C>: there is no real window to hand to native code.</li>
        <li>The system&apos;s <Link href="/docs/standard-library/desktop-apps/#dialogs">dialogs</Link> show nothing: the person cancels, so they give <C>none</C>, or <C>false</C> for <C>confirm</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={FAKE} line={257} symbol="fn set" />
        <SrcRef file={FAKE} line={28} symbol="MONITORS" label="the fake monitors" />
        <SrcRef file="compiler/interp/src/std_app.rs" line={105} symbol="dialog_id" label="dialogs cancel" />
        <SrcRef file={`${TESTS}/window-fake-reads-back-settings.kav`} label="settings, tested" />
        <SrcRef file="tests/conformance/14-standard-library/window-title-and-cursor-read-what-was-set.kav" label="title and cursor, tested" />
        <SrcRef file={`${TESTS}/window-fake-shows-nothing.kav`} label="no window, tested" />
        <SrcRef file="tests/conformance/14-standard-library/app-dialogs-are-cancelled-under-test.kav" label="dialogs, tested" />
      </div>
      <H2>Desktop preferences</H2>
      <P>
        <C>window.preferences()</C> never reads the machine in a test. <C>text_size</C> above is a generated test: each
        case gets preferences chosen from the case. Either theme, one of a few accents, high contrast and reduced motion
        on or off, and a text scale of 1, 1.25, 1.5 or 2. They stay the same until a made-up{" "}
        <C>PreferencesChanged</C> chooses new ones.
      </P>
      <P>
        Under <C>with Window = fake</C>, a test gets the defaults instead: <C>Theme.Light</C>, the accent{" "}
        <C>(r: 0.0, g: 0.47, b: 0.84)</C>, no high contrast, no reduced motion, and a text scale of <C>1.0</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={MADE_UP} line={114} symbol="fn preferences" />
        <SrcRef file={`${TESTS}/window-fake-preferences-are-generated.kav`} label="generated, tested" />
        <SrcRef file={`${TESTS}/window-fake-gives-fixed-preferences.kav`} label="defaults, tested" />
      </div>
      <H2>Input</H2>
      <P>
        No real keyboard, mouse or gamepad is read. Keys and the mouse come from the fake window.{" "}
        <C>input.pads()</C> gives no pad, or one made-up pad, decided from the case, and <C>rumble</C> does nothing.
        In a <C>test</C> block, <C>input.pads()</C> gives the pads its <Link href="#several-events-in-one-frame">scripted events</Link>{" "}
        connect, and no others.
      </P>
      <SrcRef file={MADE_UP} line={158} symbol="fn pads" />
      <H2>Choosing the events</H2>
      <P>
        A <C>test</C> block chooses its window&apos;s events with <C>with Window = fake(events: [...])</C>, a list of{" "}
        <C>Event</C>s. Here a person presses A, lets it go, and closes the window:
      </P>
      <Ex name="testing/sub-keys.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The first window the test opens gets the events in order, one at each <C>events()</C> or <C>poll()</C>.</li>
        <li>They come after the events the window&apos;s own changes give, such as the <C>Resized</C> after <C>set_size</C>.</li>
        <li>Keys, the mouse and other input come only after <C>listen_input()</C>, as on a real window. One the script reaches before that is lost.</li>
        <li>After the last event, <C>events()</C> gives <C>[]</C>.</li>
        <li><C>with Window = fake</C> with no events gives a window that gets none of its own. Only <C>Window</C>&apos;s, <C>System</C>&apos;s and <C>Ai</C>&apos;s fakes take arguments: <C>System</C>&apos;s gives <Link href="/docs/standard-library/the-machine/#changes-while-it-runs">system events</Link>.</li>
      </ul>
      <Note>
        A test never reaches the machine&apos;s devices. A <C>test</C> block given <C>Window</C> or <C>Input</C> with{" "}
        <C>uses</C> alone gets the fake too, as if it said <C>with Window = fake</C>, and a test can&apos;t ask for a real
        one. Writing <C>with Window = fake</C> changes nothing, but <C>fake(events: [...])</C> still chooses the events.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" label="spec 11.8 · test blocks" />
        <SrcRef file="compiler/interp/src/fake_script.rs" line={17} symbol="fn test_fakes" />
        <SrcRef file={FAKE} line={157} symbol="fn scripted" />
        <SrcRef file={`${TESTS}/a-test-may-script-window-events.kav`} label="scripted events, tested" />
        <SrcRef file={`${TESTS}/scripted-input-needs-listening.kav`} label="listen first, tested" />
        <SrcRef file={`${TESTS}/only-window-and-system-fakes-take-arguments.kav`} label="only Window and System, tested" />
      </div>
      <H2>Several events in one frame</H2>
      <P>
        A game sees several mouse moves between two frames. <C>fake(frames: [...])</C> takes a list of frames, each a
        list of events, and each <C>events()</C> or <C>poll()</C> gives the next frame&apos;s events together:
      </P>
      <Ex name="testing/frames.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An empty frame, <C>[]</C>, is a frame in which nothing happened.</li>
        <li><C>events: [a, b]</C> is the same as <C>frames: [[a], [b]]</C>. A fake window takes one of the two, not both.</li>
        <li>
          <C>input.pads()</C> follows the pad events, as on a real system. <C>PadConnected</C> connects a pad,{" "}
          <C>PadButton</C> and <C>PadAxis</C> move it, and <C>PadGone</C> takes it away. It moves even when the window
          isn&apos;t listening.
        </li>
        <li>A button of a pad that isn&apos;t connected connects it, with the name <C>&quot;&quot;</C>. A trigger&apos;s button and its axis are separate events. A scripted pad has no gyroscope.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" line={41} label="spec 11.8 · frames and pads" />
        <SrcRef file="docs/decisions/0238-scripting-frames-and-pads.md" label="decision 0238" />
        <SrcRef file={SCRIPT} line={96} symbol="fn next_frame" />
        <SrcRef file={SCRIPT} line={115} symbol="fn follow_pad" />
        <SrcRef file={`${TESTS}/a-test-may-script-frames.kav`} label="frames, tested" />
        <SrcRef file={`${TESTS}/scripted-pad-events-move-the-pads.kav`} label="pads, tested" />
      </div>
      <H2>Tray clicks, screen readers and menus</H2>
      <P>
        Under the fake, a <Link href="/docs/standard-library/desktop-apps/#a-tray-icon">tray icon</Link> shows nothing
        and hears no clicks: its <C>events</C> closes its channel at once. A test chooses the clicks with{" "}
        <C>with Window = fake(tray: [...])</C>, a list of <C>TrayEvent</C>s. The first tray icon the test shows gets them
        in order, then its channel closes. <C>events:</C> and <C>tray:</C> may be given together:
      </P>
      <Ex name="app/tray-test.shown" />
      <P>
        The fake window keeps an{" "}
        <Link href="/docs/standard-library/windows/accessibility/">accessibility tree</Link> and checks it, as a real one
        does. No generated event is an <C>AccessAction</C>: a test gives a screen reader&apos;s action in its{" "}
        <C>events</C> list. It comes without <C>listen_input()</C>:
      </P>
      <Ex name="window/access-test.shown" />
      <P>
        The fake window takes <Link href="/docs/standard-library/windows/menus/">menus</Link>, from{" "}
        <C>set_menu</C> and <C>show_menu</C>, and shows nothing; their contracts are still checked. No one picks, so a{" "}
        <C>MenuChosen</C> comes only when a test scripts it, without <C>listen_input()</C>:{" "}
        <C>with Window = fake(events: [Event.MenuChosen(id: &quot;save&quot;)])</C>.
      </P>
      <Note>
        These samples are only compiled here: this site doesn&apos;t run their tests.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/08-hand-written-tests.md" line={54} label="spec 11.8 · fake(tray: [...])" />
        <SrcRef file="compiler/interp/src/fake_script.rs" line={33} symbol="tray" label="tray clicks scripted" />
        <SrcRef file="compiler/interp/src/std_window_access.rs" line={27} symbol="faking" label="the fake's tree" />
        <SrcRef file="tests/conformance/14-standard-library/app-tray-fake-takes-tray-events.kav" label="tray clicks, tested" />
        <SrcRef file="tests/conformance/14-standard-library/window-access-actions-are-scripted-events.kav" label="screen reader's actions, tested" />
        <SrcRef file="tests/conformance/14-standard-library/window-menus-fake-shows-nothing.kav" label="menus on the fake, tested" />
        <SrcRef file="tests/conformance/14-standard-library/window-menu-chosen-comes-as-scripted.kav" label="menu picks, tested" />
      </div>
      <H2>Checking what is drawn</H2>
      <P>
        <C>gpu.screen(win)</C> on a fake window gives a screen whose frames go nowhere: <C>clear</C>, <C>draw</C> and{" "}
        <C>show</C> are taken and dropped. An index past the last vertex is still a panic.
      </P>
      <P>
        To check a picture, draw into a <Link href="/docs/standard-library/gpu-screens/">canvas</Link>. It needs no
        window, so it is the real one, and a test reads its pixels back. A function that takes a <C>Frame</C> draws into a
        window&apos;s frame and a canvas&apos;s alike:
      </P>
      <Ex name="testing/sub-canvas.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A machine with no GPU has no canvas: <C>gpu.canvas</C> fails, and <C>catch _ =&gt; return</C> <Link href="/docs/errors/testing/test-blocks/#ending-a-test-early">ends the test</Link>, passed.</li>
        <li><C>paint</C> is <C>not generated</C>: a <C>Frame</C> holds something open. The next section says why.</li>
      </ul>
      <P>
        <C>kavach test</C> writes the shaders of every pipeline the program makes, as <C>kavach run</C> does: in a
        function, a method or a <C>test</C> block alike. So a test can make its own pipeline:
      </P>
      <Ex name="testing/sub-pipeline.test" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/05-capabilities-are-faked.md" line={30} label="spec 11.5 · drawing" />
        <SrcRef file="compiler/interp/src/std_gpu.rs" line={172} symbol="faking" label="fake screens" />
        <SrcRef file="compiler/lower/src/lower_pipeline_maker.rs" line={21} symbol="fn pipeline_maker" label="every pipeline's shaders" />
        <SrcRef file={`${TESTS}/a-test-draws-into-a-canvas.kav`} label="canvas, tested" />
        <SrcRef file={`${TESTS}/a-test-block-may-make-a-pipeline.kav`} label="a pipeline in a test, tested" />
      </div>
      <H2>Values that hold something open</H2>
      <P>
        A type that implements <C>Drop</C> holds something open: an <C>AppWindow</C>, a <C>Frame</C>, a{" "}
        <C>FileWriter</C>, or a type of the program&apos;s own. Generated tests never make up such a value. Only the
        functions that open it make one: a made-up one would name nothing, and its <C>drop</C> would let go of what was
        never held.
      </P>
      <Ex name="testing/sub-held.test" />
      <P>
        <C>name_length</C> and <C>Lease.drop</C> are listed as <C>not generated</C>. A function that takes such a value
        is checked by its <C>example</C>s and <C>test</C> blocks, as the test checks <C>name_length</C> here.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/11-testing/02-every-function-is-tested.md" label="spec 11.2 · every function is tested" />
        <SrcRef file="compiler/interp/src/testing/values.rs" line={311} symbol="holds something open" />
      </div>
    </>
  ),
};
