import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject, loadSample } from "@/lib/samples";
import { specBlockWith } from "@/lib/spec-tables";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

const SPEC = "docs/spec/08-capabilities-and-agents/06-audit-log.md";

/** A project's main file and what it printed. */
const main = (name: string) => {
  const p = loadProject(name, ["src/main.kav"]);
  return { code: p.files[0].code, output: p.output };
};

const enforce = main("agents/audit");
const observe = main("agents/observe");
// Not a project: there a call with no terminal waits for an answer, and here it is refused at once.
const suggest = loadSample("agents/suggest");
const secretAudit = loadProject("agents/audit-secret", ["src/main.kav"]);
const restartOutcome = main("agents/restart-outcome");
const chain = main("agents/audit-chain");
const auditText = main("agents/audit-text");
const dryFiles = loadProject("agents/dry-files.dry", ["src/main.kav"]);

/** What each built-in capability does in a dry run (spec 8.5). */
const DRY: string[][] = [
  ["`Fs.read`", "Real: the program's own files. What the run changed, it reads back changed"],
  ["`Fs.write`", "Kept in memory. Nothing reaches the disk"],
  ["`Net`", "A fake network, for reading too: a `connect` fails or reaches a fake server, and `listen` and `bind` fail"],
  ["`Process`", "No program starts. `process.start` gives a child that printed nothing and ended with exit code 0"],
  ["`Ai`", "Made-up answers, so nothing costs"],
  ["`Approvals`", "No one is asked: a call that needs approval is refused"],
  ["`Env`", "Real: the variables and `cli.args()`, which a program can't change"],
  ["`System`", "Real: facts about the machine, and its changes"],
  ["`System.critical`", "Reads are real. An action, such as `terminate` or `lock`, isn't taken, and succeeds"],
  ["`Clipboard`, `Keychain`", "Empty ones in memory, for reading too: what a person keeps there is private"],
  ["`Window`, `Input`", "Windows in memory with made-up events, which end in `Closed`. Dialogs cancel, and nothing is shown"],
  ["`Audio`, `Microphone`, `Serial`", "As on a machine with no such device"],
  ["`Console`, `Clock`, `Random`, `Gpu`", "Real: they change nothing outside the program"],
  ["`Foreign`, `extern`", "C code can't be simulated: the run stops with a panic at the call, naming it"],
];
const signed = main("agents/audit-signed");

/** The head of a sample's agent: its first line and its settings, the rest left out. */
const agentHead = (code: string) => {
  const lines = code.split("\n");
  const start = lines.findIndex((l) => l.startsWith("agent "));
  const settings = lines.findIndex((l, i) => i > start && l.trim().startsWith("settings "));
  if (start < 0 || settings < 0) throw new Error("agentHead: no agent with settings");
  return [...lines.slice(start, settings + 1), "    …", "}"].join("\n");
};

/** One program's agent settings, with what the shared program printed under them. */
function ModeRun({ run }: { run: { code: string; output?: string } }) {
  return <CodeBlock code={agentHead(run.code)} file="the agent" output={run.output} />;
}

// ---------- Agent Modes ----------

export const modesDoc: LessonDoc = {
  lead: "Each agent runs in a mode, set in its settings: Observe only reports, Suggest asks a person every time, Enforce acts. Trust is earned step by step.",
  simple: <>Modes let you trust a new agent step by step, like a new employee: at first you only note what its rules would have stopped, then a person approves every action, and finally it works on its own within its rules.</>,
  minutes: 5,
  before: ["agents/agents"],
  body: (
    <>
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Mode</th>
              <th className="py-2 pr-4 font-bold">Capability calls</th>
              <th className="py-2 font-bold">Limits and approvals</th>
            </tr>
          </thead>
          <tbody>
            {[
              ["Observe", "run normally", "only reported: \"would be refused\""],
              ["Suggest", "each one waits for a person to approve it", "shown with each request"],
              ["Enforce (the default)", "run when allowed", "enforced: a broken limit refuses, an approval waits"],
            ].map(([mode, calls, rules]) => (
              <tr key={mode} className="border-b border-line align-top">
                <td className="py-2 pr-4 whitespace-nowrap"><C>{mode}</C></td>
                <td className="py-2 pr-4 text-muted">{calls}</td>
                <td className="py-2 text-muted">{rules}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>One program, a refund agent with <C>amount &lt;= 500</C>, asked for 400 and then 900. It prints its audit log at the end:</P>
      <CodeBlock code={enforce.code} file="src/main.kav" />
      <P>The same program with <C>mode: AgentMode.Observe</C> in its settings: both refunds run, and the log says which one the rules would have refused:</P>
      <ModeRun run={observe} />
      <Note>
        A company can run a new agent beside the old process in <C>Observe</C> for a week, read what it would have
        blocked, then switch to <C>Suggest</C> or <C>Enforce</C>: one word in the agent&apos;s{" "}
        <Link href="/docs/agents/agents/settings/">settings</Link>, seen in review. The mode is worked out when the
        program is built, so an executable keeps the mode it was built with.
      </Note>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>In <C>observe</C> mode, a call breaks a limit. What happens?</>,
      options: ["It runs, and the audit log says it would be refused", "It is refused, as in enforce", "The program stops"],
      answer: 0,
      explain: "observe only reports. It is how an agent earns trust before its rules act.",
    },
  ],
};

export const observeDoc: LessonDoc = {
  lead: "observe: calls run normally, and limits and approvals are only reported.",
  simple: <>In observe mode the agent works as usual, and its rules only take notes, like a referee who writes down fouls without stopping the game. The notes show what the rules would have stopped.</>,
  minutes: 2,
  body: (
    <>
      <ModeRun run={observe} />
      <P>The 900 refund ran. Its verdict, <C>would be refused</C>, is the evidence for deciding when to enforce.</P>
    </>
  ),
};

export const suggestDoc: LessonDoc = {
  lead: "suggest: every capability call waits for a person to approve it.",
  simple: <>In suggest mode the agent is like a trainee who must ask before every action: nothing happens until a person says yes. A call that breaks a limit is refused without asking anyone.</>,
  minutes: 2,
  body: (
    <>
      <ModeRun run={suggest} />
      <P>
        Each call asks a person. This program runs outside a project, with no terminal, so no one can be asked and
        the 400 refund is refused at once. The 900 refund breaks the limit, so it is refused before anyone would be
        asked.
      </P>
      <P>
        In a project, a request waits for an answer instead, at the terminal or from{" "}
        <C>kavach approve</C>, as an <Link href="/docs/agents/agents/approve/">approval</Link> does.
      </P>
    </>
  ),
};

export const enforceDoc: LessonDoc = {
  lead: "enforce, the default: allowed calls run by themselves, a broken limit refuses, and an approval waits for a person.",
  simple: <>This is the mode an agent gets when you choose none: like a trusted employee, it acts on its own, but its rules still hold every time.</>,
  minutes: 2,
  body: (
    <>
      <ModeRun run={enforce} />
      <P>An agent whose settings name no <C>mode</C> runs in <C>Enforce</C>: its limits and approvals always act.</P>
    </>
  ),
};

export const dryRunDoc: LessonDoc = {
  lead: "kavach run --dry-run shows what a program would do, and changes nothing: every call that acts on the outside world is simulated and printed.",
  simple: <>A dry run is a rehearsal: the program goes through every step, but nothing real happens. Each outside call gets a pretend answer, so you see what would happen without touching anything or paying for an AI.</>,
  minutes: 5,
  body: (
    <>
      <Terminal commands session="kavach run --dry-run refunds.kav" />
      <Ex name="agents/dry-refund.dry" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The bank&apos;s code never ran: no <C>the bank moves real money here</C> line.</li>
        <li>The refund got a made-up <C>Receipt</C>, generated from its type. The same seed gives the same values every run.</li>
        <li>Limits and approvals are still checked: the 900 refund fails as it would for real, and its <C>[dry run]</C> line says <C>refused</C> and why.</li>
        <li><C>ask</C> is answered the same way, so no model is called and nothing costs.</li>
      </ul>
      <Note>
        Each <C>[dry run]</C> line goes to the error output, apart from what the program prints. These pages show
        them after the program&apos;s own lines.
      </Note>
      <H2>Files, the network and programs</H2>
      <P>
        A dry run should show what the real run would do, so it reads the program&apos;s real files. It never writes
        them: a write stays in memory, and the run reads it back from there. Nothing here changed{" "}
        <C>prices.txt</C> on the disk, and <C>git</C> never started:
      </P>
      <CodeBlock code={dryFiles.files[0].code} file="src/main.kav" output={dryFiles.output} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each call that would have changed something, reached the network or started a program prints a line, with its path, address or name, but not what it writes.</li>
        <li>A write fails where the real one would: here the folder <C>reports</C> doesn&apos;t exist. It also fails when a folder is in the way or the file is read-only. Other reasons, such as a full disk, aren&apos;t known, so it succeeds.</li>
      </ul>
      <P>What each built-in capability does:</P>
      <Table header={["Capability", "In a dry run"]} rows={DRY} wrapFirst />
      <H2>Good to know</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An agent&apos;s <Link href="/docs/agents/audit-log/">audit log</Link> isn&apos;t written. Its entries go to the error output, each with the model an <C>ask</C> would use.</li>
        <li><C>std.log</C>&apos;s events go to the console, not to the file or the collector <C>[log]</C> names.</li>
        <li><C>app.data_dir</C> and the others give the real path, and make the folder in memory only.</li>
        <li><C>fs.watch</C> hears the changes other programs make, not the run&apos;s own.</li>
        <li>A <C>spawn process</C> child is a dry run too, with changes of its own.</li>
        <li>Only <C>kavach run</C> has it: <C>--native</C> can&apos;t be given with it, and a built program has none.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/05-agent-modes.md" line={123} symbol="Built-in capabilities in a dry run" label="spec 8.5 · dry runs" />
        <SrcRef file="docs/decisions/0276-a-dry-run-touches-nothing.md" label="decision 0276" />
        <SrcRef file="tools/cli/tests/dry_run.rs" label="tested" />
      </div>
    </>
  ),
};

// ---------- Audit Log ----------

export const auditDoc: LessonDoc = {
  lead: "The runtime writes down every capability call an agent makes, with its arguments, its verdict and its result. No line of your code has to remember to.",
  simple: <>The audit log is like a ship&apos;s logbook that writes itself: every outside action the agent takes is noted, with what was asked and what happened. Entries are only ever added, never taken out.</>,
  minutes: 3,
  before: ["agents/agent-modes"],
  body: (
    <>
      <P>
        It is off until the agent&apos;s <Link href="/docs/agents/agents/settings/">settings</Link> turn it on with an{" "}
        <C>Audit</C>. The file is <C>audit.log</C> in the agent&apos;s folder, <C>agents/&lt;Name&gt;/</C>, unless the{" "}
        <C>Audit</C> names another:
      </P>
      <ModeRun run={enforce} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each entry starts with the time (left out here, so the output is the same on every run), the agent and the event.</li>
        <li>The event has its number, as <C>request#2</C>: the same as in the id of a request a person approves, <C>RefundBot-2-1</C>, so an approved call&apos;s entry is found by its request. An agent with a journal keeps counting across restarts.</li>
        <li>Each <Link href="/docs/agents/controlling-agents/">control</Link>, such as a pause, is a line too, with who gave it: <C>control: paused by anna (audit)</C>.</li>
        <li><C>verdict</C> says what the checks decided, and why; <C>result</C> says what happened.</li>
        <li>Refused calls are written too. The log only grows: nothing is ever taken out.</li>
        <li>A <Link href="/docs/agents/agent-modes/dry-runs/">dry run</Link> doesn&apos;t write the log: it prints the entries to the error output. <C>kavach test</C> writes none either, so a test&apos;s calls never stand among real ones.</li>
        <li>
          Each record ends with <C>prev:</C>, the hash of the record before it (below). The program prints{" "}
          <C>…</C> in place of a hash that changes with the time.
        </li>
      </ul>
      <H2>Each record holds the hash of the one before</H2>
      <P>
        Someone who can write the file could change it: take out a refund, or make one smaller. So each record ends
        with <C>prev:</C>, the SHA-256 of the whole record before it, as written. The first record of a file has 64
        zeros. A record is an entry or a note: a line that doesn&apos;t start with two spaces, and the indented lines
        after it.
      </P>
      <P>
        A value with a line break goes on in a line of its own, indented by two spaces, so where a record ends is never
        in doubt. Text in a call&apos;s arguments has none: it is quoted, with a line break written <C>\n</C>. A line
        break comes only from a result shown as it prints, such as a <C>String</C> an <C>ask</C> answered, or from a
        type&apos;s own <C>Display</C> form. Here a message over two lines stays on its record&apos;s first line:
      </P>
      <CodeBlock code={auditText.code} file="src/main.kav" />
      <Terminal session={auditText.output ?? ""} />
      <P>
        <C>kavach audit verify</C> reads the records in turn and checks each <C>prev</C>. Here a refund agent writes two
        records, the log is checked, then the program changes the first record&apos;s amount, as a person with the file
        could:
      </P>
      <CodeBlock code={chain.code} file="src/main.kav" />
      <Terminal session={chain.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The changed record looks fine on its own. The next one shows it: its <C>prev</C> is the hash of the record
          as it was. <C>verify</C> names the first record that breaks, with its line, and exits with code 1. A log that
          holds exits with 0.
        </li>
        <li>
          A record removed, or put in, breaks the chain the same way. A record removed from the start does too: the
          first record&apos;s <C>prev</C> is then not 64 zeros.
        </li>
        <li>
          Records cut from the end break nothing, as no record comes after them. A copy of the last hash kept
          elsewhere shows that, or the copy a log collector got (<C>otlp: true</C>,{" "}
          <Link href="/docs/agents/monitoring-agents/">Monitoring Agents</Link>).
        </li>
        <li>The chain is always on, and goes on from the file&apos;s last record after a restart. In JSON Lines, <C>prev</C> is each line&apos;s last field.</li>
      </ul>
      <H2>Signed records</H2>
      <P>
        Someone who can write the file could also write a whole new chain. A signature stops that.{" "}
        <C>Audit(signing_key_env: &quot;AUDIT_KEY&quot;)</C> names the environment variable that holds an Ed25519
        secret key, as base64. Make the key once with{" "}
        <Link href="/docs/standard-library/cryptography/">std.crypto</Link>:
      </P>
      <Ex name="agents/audit-key.shown" />
      <P>
        Each record then gets a <C>signature:</C> line after its <C>prev:</C> line, and <C>verify --key</C> checks each
        one with the public key. The key here is an example, made for this page only: never sign real records with it, make your own with the program above.
      </P>
      <CodeBlock code={signed.code} file="src/main.kav" />
      <Terminal session={signed.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The key is read when the agent starts. Without it the program stops there, as the first run shows, so no
          record is ever written unsigned. Only the real environment is read, not a <C>.env</C> file.
        </li>
        <li>The secret key never appears in the log.</li>
        <li>
          A record that someone else signed, or nobody, fails with <C>it is not signed by the key</C>. Without{" "}
          <C>--key</C>, <C>verify</C> checks only the chain, and says so: <C>signatures not checked (give --key)</C>.
        </li>
        <li>Never commit a real key or type it into a command line, as above: shells keep a history.</li>
      </ul>
      <H2>What an ask cost</H2>
      <P>
        An <C>ask</C> that reached a model has a <C>model:</C> line with the tokens it took, then a <C>cost:</C> line
        with what every try cost and how far to trust it (
        <Link href="/docs/agents/ask/usage-and-cost/">usage and cost</Link>):
      </P>
      <CodeBlock code={specBlockWith("08-capabilities-and-agents/06-audit-log.md", "8.6", "cost: about")} file="audit.log, as spec 8.6 shows it" lang="text" />
      <P>A model with no known price says so, and the cost is never written as 0:</P>
      <CodeBlock code={specBlockWith("08-capabilities-and-agents/06-audit-log.md", "8.6", "cost: not known")} file="audit.log, as spec 8.6 shows it" lang="text" />
      <P>
        A count of a prompt&apos;s tokens (<Link href="/docs/agents/ask/counting-tokens/">ai.count</Link>) has an entry
        too, <C>Ai.count</C>. Its result is the count, so a count made offline says so. It takes no tokens and has no{" "}
        <C>cost:</C> line:
      </P>
      <CodeBlock code={specBlockWith("08-capabilities-and-agents/06-audit-log.md", "8.6", "ai.count(")} file="audit.log, as spec 8.6 shows it" lang="text" />
      <P>
        In the JSON Lines format, the entry&apos;s <C>cost</C> is <C>{'{"dollars": "0.003568", "note": "estimate: …"}'}</C>,
        with the dollars as text so no digit is lost, or <C>{'{"unknown": "no price for gpt-5.5"}'}</C>.
      </P>
      <H2>Secrets stay out</H2>
      <P>
        An argument of a <C>secret</C> parameter is written as <C>&lt;secret&gt;</C>. So are a <C>secret</C> field
        and the result of a method with <C>-&gt; secret T</C>:
      </P>
      <CodeBlock code={secretAudit.files[0].code} file="src/main.kav" output={secretAudit.output} />
      <H2>A log that can&apos;t be written</H2>
      <P>
        An agent never goes on unrecorded. Here the log is a folder (<C>file: &quot;.&quot;</C>), so no entry can be
        written to it, as on a full disk:
      </P>
      <Ex name="agents/audit-unwritable" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          An entry is written after its call, so the first call has run. Its entry is printed to standard error
          instead, with a line saying the audit log can&apos;t be written.
        </li>
        <li>
          From then on, each call first tries to write to the log. Until that works, the call is refused with{" "}
          <C>Denied</C>, without running, and the rest of the program goes on.
        </li>
        <li>
          The reason ends with the system&apos;s own words: here Windows&apos;s, and{" "}
          <C>No space left on device (os error 28)</C> for a full disk on Linux.
        </li>
        <li>
          When the log can be written again, its first line says so:{" "}
          <C>audit log writable again (1 entry printed to standard error)</C>.
        </li>
      </ul>
      <H2>A handler that panics</H2>
      <P>
        A handler that panics is stopped there, and the log gets a line naming the agent and the handler:{" "}
        <C>Picker pick panicked: &lt;message&gt; at &lt;file&gt;:&lt;line&gt;</C>. The send fails with the same{" "}
        <C>panicked: …</C>: see <Link href="/docs/agents/running-an-agent/">Running an Agent</Link>.
      </P>
      <P>
        In a durable agent the event runs again at the next start, and each run that panics writes the line again.
        After it comes the outcome line below, ending <C>error panicked: …</C>. The sender is gone after a restart, so
        nothing else is told, unless a program sent the same event again: that send fails with the same{" "}
        <C>panicked: …</C>.
      </P>
      <H2>An event that finishes after a restart</H2>
      <P>
        An event that runs again after a restart has no sender: the program that sent it is gone. So however it ends,
        its outcome goes in the log with the event&apos;s number. Here the program stops in the middle of an event,
        twice. The first event then succeeds, and the second is declined:
      </P>
      <CodeBlock code={restartOutcome.code} file="src/main.kav" />
      <Terminal session={restartOutcome.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The line is written for every such event, whether <C>start</C> waited for it, as here, or it went on after{" "}
          <Link href="/docs/agents/agents/approve/">asking a person</Link>.
        </li>
        <li>
          An error nothing read also goes to standard error, so it is seen with the audit log off too. That is the last
          line above. The program goes on, and its exit code doesn&apos;t change.
        </li>
        <li>
          A program that sent the same event again gets the outcome too, and reads the error, so then nothing is
          printed.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 8.6 · audit log" />
        <SrcRef file="docs/decisions/0186-audit-records-in-a-hash-chain.md" label="decision 0186 · the hash chain" />
        <SrcRef file="runtime/core/src/agents/chain.rs" line={71} symbol="pub(super) fn append" label="chaining and signing, in the runtime" />
        <SrcRef file="runtime/core/src/agents/chain_check.rs" line={18} symbol="pub fn verify_chain" label="what kavach audit verify checks" />
        <SrcRef file="tools/cli/tests/audit.rs" label="the chain and signatures, tested" />
        <SrcRef file="runtime/core/src/agents.rs" line={141} symbol="pub fn cost_shown" label="the cost line, in the runtime" />
        <SrcRef file="tools/cli/tests/ai_costs.rs" line={187} symbol="an_ask_with_no_price_is_counted_apart_in_the_totals" label="cost lines, tested" />
        <SrcRef file="tools/cli/tests/durable_restarts.rs" label="outcomes after a restart, tested" />
        <SrcRef file="docs/decisions/0073-durable-agents-across-restarts.md" label="decision 0073" />
        <SrcRef file="docs/decisions/0072-approvals-that-wait-across-restarts.md" label="decision 0072" />
      </div>
    </>
  ),
};
