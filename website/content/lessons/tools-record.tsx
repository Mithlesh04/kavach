import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { specTables } from "@/lib/spec-tables";
import { H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- The kavach Command › record and replay ----------
//
// Spec 10.18 (decision 0173). The story sample runs in the site's check:
// record, run, replay, run, and a changed program replayed.

const FILE = "10-modules-and-packages/18-recording-and-replaying-a-run.md";
const story = loadProject("tools/record", ["src/main.kav", "changed.kav"]);

/** What a run asks the outside world, and how the journal writes it. */
const asked = () => {
  const t = specTables(FILE, "10.18").find((x) => x.header[0] === "The program asks");
  if (!t) throw new Error("spec 10.18: no table of what is recorded");
  return t;
};

export const recordDoc: LessonDoc = {
  lead: "kavach run --record writes what a run got from outside to a journal; kavach run --replay runs the program again with the same answers.",
  simple: <>Like a flight recorder: it notes every reading the program took from the world, the time, random numbers, files. Played back, the program sees exactly the same readings again, so a run that went wrong can be watched again, step by step, as it happened.</>,
  minutes: 4,
  before: ["tools/the-kavach-command/run"],
  body: (
    <>
      <P>
        A run depends on what the program gets from outside: the time, random numbers, environment variables and the
        files it reads. With <C>--record</C>, each answer goes into a journal. With <C>--replay</C>, the program runs
        again and gets the same answers, in the same order, without asking the outside world. So a nightly job that
        failed, or a result someone must check, can be run again exactly.
      </P>
      <CodeBlock code={story.files[0].code} file="src/main.kav" />
      <Terminal session={story.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The recorded run found no <C>visits.txt</C>, so it counted <C>visit 1</C>. The next run read the <C>1</C> it wrote.</li>
        <li>The replay got the recorded answer, no file, and counted <C>visit 1</C> again, though the file now holds <C>2</C>.</li>
        <li>Only questions are replayed. Everything else happens for real: the replay wrote <C>visits.txt</C> again, so the last run counts <C>visit 2</C>.</li>
      </ul>
      <H2>What is recorded</H2>
      <Table header={asked().header} rows={asked().rows} wrapFirst />
      <P>
        What doesn&apos;t come from outside is not written: numbers drawn inside{" "}
        <Link href="/docs/standard-library/random-numbers/"><C>random.seeded</C></Link>, a frozen clock, and the
        fakes of <C>kavach test</C>. Printing, writing files, the network, other programs and AI models are not
        recorded yet: a replay does them for real.
      </P>
      <H2>The journal</H2>
      <P>
        The journal is a file of JSON lines. The first says what it is; each other line is one answer, in the order
        the program asked: the question, written as code, and what it gave (<C>ok</C>) or how it failed (
        <C>error</C>):
      </P>
      <SpecCode file={FILE} number="10.18" text={'{"journal":"run","version":1}'} name="run.journal" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A file&apos;s bytes are written as base64 text. A failed read keeps its <C>FsError</C> and the system&apos;s reason, so the replay fails the same way.</li>
        <li>The journal is written as the program runs, so a run that panics or is stopped still leaves what it asked until then.</li>
        <li>It is the journal of <Link href="/docs/agents/durable-agents/">durable agents</Link> made general: there, one handler&apos;s calls; here, every answer of a whole run.</li>
      </ul>
      <H2>Secrets stay out</H2>
      <P>
        A journal holds the values the program read, except <Link href="/docs/agents/secrets/">secrets</Link>. An
        environment variable&apos;s value is a secret, so it is never written. Its line says only that the answer was
        a secret, so the order of the answers stays:
      </P>
      <SpecCode file={FILE} number="10.18" text={'"secret":true'} name="run.journal" lang="text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>That a variable is not set is written, <C>null</C>, as that is not the secret.</li>
        <li>A replay that reaches a secret stops at the line that asked, as a replay that differs does. Run the program without <C>--replay</C> instead.</li>
        <li>A file&apos;s contents are not a secret: the journal holds every file the program read, whole. Keep a journal as carefully as those files.</li>
      </ul>
      <H2>A replay that differs stops</H2>
      <P>
        Each question takes the journal&apos;s next answer, and the journal is never guessed at. A program that asks
        something else stops at the line that asked, naming the answer&apos;s number and both questions. The last
        command of the story above replays a changed program, which reads another file:
      </P>
      <CodeBlock code={story.files[1].code} file="changed.kav" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A program changed since the recording replays as long as it asks the same questions in the same order: that is how a fix is checked against the run that failed.</li>
        <li>A program that ends before it asked for every answer is an error too, with exit code 1, naming the first answer it left.</li>
        <li>A replay doesn&apos;t wait: the recorded run waited already, so <C>sleep</C> returns at once. Other tasks still take their turn there.</li>
      </ul>
      <H2>Where it works</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>--record</C> and <C>--replay</C> are Kavach&apos;s own flags, so they come before the file: <C>kavach run --replay run.journal app.kav -- --day 3</C>.</li>
        <li>They work in the interpreter, for one run. With <C>--native</C>, <C>--hot</C>, <C>--watch</C> or <C>--dry-run</C>, <C>kavach run</C> says so and runs nothing.</li>
        <li>One journal holds every task&apos;s questions, in the order they were asked. Tasks <Link href="/docs/concurrency/taking-turns/">take turns</Link> in a fixed order, so a replay asks in the same order, unless a turn depended on how long something outside took.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 10.18 · recording and replaying" />
        <SrcRef file="docs/decisions/0173-record-and-replay.md" label="decision 0173" />
        <SrcRef file="runtime/core/src/journal/run.rs" line={130} symbol="pub fn answer" label="each answer, recorded or replayed" />
        <SrcRef file="compiler/interp/src/recorded.rs" line={166} symbol="fn recorded_fs" label="file reads" />
        <SrcRef file="tools/cli/tests/record_replay.rs" line={53} symbol="a_replay_prints_what_the_recorded_run_printed" label="replay, tested" />
        <SrcRef file="tools/cli/tests/record_replay.rs" line={87} symbol="a_secret_stays_out_of_the_journal" label="secrets stay out, tested" />
        <SrcRef file="tools/cli/tests/record_replay.rs" line={111} symbol="a_replay_stops_where_the_program_asks_something_else" label="a replay that differs, tested" />
        <SrcRef file="tools/cli/tests/record_replay.rs" line={148} symbol="record_and_replay_are_for_one_interpreted_run" label="one interpreted run, tested" />
      </div>
    </>
  ),
};
