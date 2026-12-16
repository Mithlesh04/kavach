import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Limits } from "./limits";
import { Ex, H2, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

const LOG = "12-log.md";
const LOG_TEST_LINE = 301;

// ---------- Logging ----------

const levels = loadProject("logging/levels", ["kavach.toml", "src/main.kav"]);

export const loggingDoc: LessonDoc = {
  lead: "A log event is a record you define, not a string. log.info, warn, error and debug write it, and the program's owner decides where it goes.",
  simple: <>A log is like a ship&apos;s logbook: the program writes down what happened as it runs. Each entry is a form with the same boxes every time, so entries are easy to search and count later.</>,
  minutes: 5,
  before: ["types/records"],
  body: (
    <>
      <Ex name="agents/sub-log" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>type OrderPlaced: LogEvent</C> makes the record an event. Only events can be logged: <C>log.info(&quot;order placed&quot;)</C> is a compile error (below).</li>
        <li>Each event is one line: the level, then the event as it prints. Every entry of a kind has the same fields, so logs can be searched and counted.</li>
        <li>A <C>secret</C> field is written as <C>&lt;secret&gt;</C>.</li>
      </ul>
      <P>Logging plain text out of habit is refused, and the message shows the record to declare:</P>
      <Ex name="habits/log-text.fails" />
      <H2>Levels</H2>
      <ModuleTable file="12-log.md" number="14.12" first="Function" />
      <P>Events below the lowest level written are left out. <C>kavach.toml</C> sets it; here only warnings and errors are written:</P>
      <CodeBlock code={levels.files[0].code} file="kavach.toml" lang="toml" />
      <CodeBlock code={levels.files[1].code} file="src/main.kav" output={levels.output} />
      <P>The same settings send lines to a file, which starts a new one at a size you choose, or to an OpenTelemetry collector. See <Link href="/docs/tools/settings/">Settings</Link>.</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>keep</C>, how many older files stay, is 1 or more: 0 is an error in <C>kavach.toml</C>.</li>
        <li>A log file that can&apos;t be opened stops the program at the first event, with a panic that names the file, so a program never runs without the log you asked for.</li>
        <li>A line that can&apos;t be written later, as on a full disk, is dropped, and the program goes on.</li>
      </ul>
      <H2>No capability needed</H2>
      <Ex name="logging/no-uses" />
      <P>
        <C>refund</C> is <C>pub</C> and logs, yet has no <C>uses</C>: where events go is the owner&apos;s choice, not
        the code&apos;s, and the code can&apos;t read them back.
      </P>
      <H2>Traces</H2>
      <P>
        A trace follows one piece of work, such as a request, through the program and the services it calls. It is
        made of spans: <C>log.span(name) {"{ … }"}</C> runs its block as one span, timed from its start to its end. The
        block is a plain block: see <Link href="/docs/basics/blocks-given-to-a-call/">Blocks Given to a Call</Link>.
      </P>
      <Ex name="logging/span" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>log.trace_id()</C> is the trace&apos;s id, 32 hexadecimal digits, or <C>none</C> outside a span: for an error page or a header in a reply.</li>
        <li><C>log.traceparent()</C> is the span&apos;s W3C <C>traceparent</C> header, and <C>from:</C> continues the trace one names. Together they carry a trace over any connection: a queue, gRPC metadata, a file.</li>
        <li>A span inside another is its child. A task keeps the trace of the code that spawned it.</li>
        <li>Each event written inside a span carries the span&apos;s trace and span ids. A span whose block fails is marked as an error.</li>
        <li>HTTP joins traces with no code: <C>http.serve</C> runs each handler in a span that continues the caller&apos;s trace, and <C>http.request</C> sends it. The span is named by the method (<C>GET</C>), never the path, which can hold ids and tokens. See <Link href="/docs/networks/http/serving/">Serving</Link>.</li>
        <li><C>log.name_span(name)</C> renames the current span, once the code knows what it is doing; outside a span it does nothing. Give it one of a few names, such as a route&apos;s pattern (<C>{'"GET /orders/\\{id}"'}</C>), not text with ids in it.</li>
        <li>With <C>[log.otlp]</C> set, each span goes to the collector when it ends. Without it, spans are sent nowhere.</li>
        <li>
          With the environment variable <C>KAVACH_TRACE</C> set to a file&apos;s path, each span is also written to that
          file when it ends, as a Chrome trace. Perfetto (ui.perfetto.dev) and <C>chrome://tracing</C> show it on a
          timeline, thread by thread: a game that runs each frame as <C>log.span(&quot;frame&quot;) {"{ … }"}</C> sees
          its frame times there. Spans are written as they end, so a crash keeps those already written. See{" "}
          <Link href="/docs/tools/settings/">Settings</Link>.
        </li>
        <li>
          The GPU&apos;s work is timed too, when the GPU can time it (timestamp queries): each frame drawn{" "}
          (<C>gpu frame</C>) and each GPU <C>map</C> (<C>gpu map</C>) is an event on a row of its own, <C>GPU</C>,
          as long as the GPU worked on it. It starts where the CPU sent the work, since the GPU&apos;s clock isn&apos;t the
          CPU&apos;s.
        </li>
        <li>
          <C>kavach run --tracy</C> and <C>kavach build --tracy</C> show the same live in the Tracy profiler: each span
          is a Tracy zone on its task&apos;s row, and the GPU&apos;s timed work a Tracy GPU context. The program waits
          for nothing; Tracy&apos;s viewer, on the same machine, connects when it starts. A program built without{" "}
          <C>--tracy</C> holds none of Tracy.
        </li>
        <li>
          Each task has a row of its own. In native code, tasks that take turns on one thread are Tracy fibers, one row
          per task (<C>task 7</C>, by the task&apos;s number), whichever thread runs it; a task with a thread of its own
          has that thread&apos;s row. So a task&apos;s spans nest only among themselves and show their exact time.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/12-log.md" line={116} label="spec 14.12 · Tracy" />
        <SrcRef file="runtime/tracy/src/fibers.rs" line={45} symbol="pub(crate) fn enter" label="a fiber per task" />
        <SrcRef file="tools/cli/tests/frames.rs" line={179} symbol="tasks_taking_turns_run_as_tracy_fibers" label="fibers, tested" />
        <SrcRef file="docs/decisions/0175-tracy-fibers.md" label="decision 0175" />
        <SrcRef file="tools/cli/tests/frames.rs" line={120} symbol="only_a_program_built_with_tracy_holds_it" label="--tracy, tested" />
        <SrcRef file="docs/decisions/0123-tracy-for-live-profiling.md" label="decision 0123" />
      </div>
      <H2>Metrics</H2>
      <P>
        Numbers a program counts or measures go to the collector every 10 seconds as OpenTelemetry metrics, when{" "}
        <C>[log.otlp]</C> is set. Without it, they are kept nowhere and cost almost nothing:
      </P>
      <SpecCode file={`14-standard-library/${LOG}`} number="14.12" text={"log.count("} />
      <ModuleTable file="12-log.md" number="14.12" first="Function" heading="Metrics" />
      <P>
        Each also takes <C>attributes</C>, a <C>{"{String: String}"}</C> dict that is empty unless given. Each name and set
        of attributes is a series of its own, whatever order the attributes are written in:
      </P>
      <Ex name="logging/metric-attributes" />
      <P>
        Give attributes with few values, such as a route&apos;s pattern, a method or a status, never ids: each new
        value makes a new series to keep and send. Like events, spans and metrics need no capability.
      </P>
      <P>
        A histogram&apos;s default buckets are for milliseconds, so put the unit in the name (<C>_ms</C>). For values
        in another unit, <C>bounds:</C> gives the buckets&apos; upper bounds, in strictly increasing order, no bound twice (a <C>require</C>). A series&apos; first
        value sets its bounds; later ones keep them:
      </P>
      <Ex name="logging/histogram-bounds" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/14-standard-library/${LOG}`} label="spec 14.12 · traces and metrics" />
        <SrcRef file="tests/conformance/14-standard-library/spans-carry-the-trace.kav" label="spans, tested" />
        <SrcRef file="tools/cli/tests/log.rs" symbol="spans_and_metrics_go_to_the_collector" line={LOG_TEST_LINE} label="sent to a collector, tested" />
        <SrcRef file="tools/cli/tests/log.rs" symbol="server_spans_are_named_by_method_not_path" line={381} label="named by method, tested" />
        <SrcRef file="docs/decisions/0107-traces-and-metrics.md" label="decision 0107" />
        <SrcRef file="tools/cli/tests/frames.rs" symbol="a_frame_is_timed_and_written_as_a_chrome_trace" label="Chrome trace, tested" />
      </div>
      <H2>Sampling</H2>
      <P>
        An event that happens very often can be sampled: only one in <C>n</C> is written.{" "}
        <C>log.sample&lt;E&gt;(every: n)</C> gives a <C>LogSampler&lt;E&gt;</C>, with <C>debug</C>, <C>info</C>,{" "}
        <C>warn</C> and <C>error</C> as <C>log</C> has, for events of type <C>E</C> only. The code chooses which events,
        not a setting:
      </P>
      <Ex name="logging/sample" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The sampler counts its calls, at every level together, and writes the first, then each <C>n</C>th after it. There is no chance in it: the same calls write the same events.</li>
        <li><C>n</C> is 1 or more, a <C>require</C>. With <C>every: 1</C> every event is written.</li>
        <li>It takes only events of its type: <C>retries.warn(Started())</C> is a compile error.</li>
        <li>Copies of a sampler share its count, as a <C>Shared</C> value&apos;s copies do, so the functions and tasks it is given to count together. So it can&apos;t be a module constant: make it in a function and pass it on.</li>
        <li>A sampled event is then written as any event is: below the lowest level, it is left out.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/14-standard-library/${LOG}`} line={139} label="spec 14.12 · sampling" />
        <SrcRef file="stdlib/log/log.kav" line={131} symbol="pub fn sample" />
        <SrcRef file="stdlib/log/log.kav" line={139} symbol="pub type LogSampler" />
        <SrcRef file="tests/conformance/14-standard-library/log-sample-writes-one-in-every.kav" label="one in every n, tested" />
        <SrcRef file="tests/conformance/14-standard-library/log-sample-copies-share-the-count.kav" label="copies share the count, tested" />
        <SrcRef file="tests/conformance/14-standard-library/log-sample-takes-only-its-event-type.kav" label="its type only, tested" />
        <SrcRef file="tests/conformance/14-standard-library/log-sample-every-must-be-positive.kav" label="n of 1 or more, tested" />
      </div>
      <H2>Limits and sizes</H2>
      <Limits id="logging" />
    </>
  ),
};
