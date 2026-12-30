import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

const SPEC = "docs/spec/08-capabilities-and-agents/11-controls.md";
const story = loadProject("agents/controls", ["src/main.kav"]);
const cancelled = loadProject("agents/controls-cancel", ["src/main.kav"]);
const events = loadProject("agents/controls-events", ["src/main.kav"]);

// ---------- Controlling Agents ----------

export const controlsDoc: LessonDoc = {
  lead: "A running agent can be paused, resumed and stopped. While it is paused, nothing it does reaches the world.",
  simple: <>Pausing an agent is like pressing pause on a video: everything waits where it is. Nothing is lost, and when you press play it goes on from the same place.</>,
  minutes: 4,
  before: ["agents/durable-agents"],
  body: (
    <>
      <P>
        <C>start</C> gives a handle to the running agent. Its <C>pause</C>, <C>resume</C> and <C>stop</C> act on the
        agent at once:
      </P>
      <Ex name="agents/controls-pause" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <b>Pause.</b> Each capability call and <C>ask</C> of the agent waits before it is made, so nothing reaches
          the world. The refund was sent while the agent was paused, and paid only after <C>resume</C>.
        </li>
        <li>
          <b>Stop.</b> Each later call through this handle is refused with{" "}
          <C>Denied(&quot;RefundBot was stopped&quot;)</C>. An event the stop cut off stays unfinished in the journal,
          and goes on at the next <C>start</C>.
        </li>
        <li>They need no capability: the code that holds the handle started the agent.</li>
        <li>Each control is written to the <Link href="/docs/agents/audit-log/">audit log</Link>, with who gave it: from code, <C>by the program</C>.</li>
      </ul>
      <Table
        header={["Control", "Does", "After a restart"]}
        rows={[
          ["`bot.pause()`", "Calls and `ask` wait; a request's deadline keeps running", "Kept: the agent starts paused"],
          ["`bot.resume()`", "The waiting calls go on, within a second", "Kept"],
          ["`bot.stop()`", "This handle's calls are refused; its events stay unfinished", "Not kept: a new `start` gives a new handle"],
        ]}
      />
      <P>
        A person can do the same without the program, from <Link href="/docs/agents/controlling-agents/the-command-line/">the
        command line</Link>, and code can end one event for good: <Link href="/docs/agents/controlling-agents/from-code/">from code</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 8.11 · controlling a running agent" />
        <SrcRef file="docs/decisions/0321-controls-for-running-agents.md" label="decision 0321 · why" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>An agent is paused while one of its events runs. What happens at that event&apos;s next capability call?</>,
      options: [
        "It waits until the agent is resumed, then is made",
        "It is refused, and the event fails",
        "It is made, as the event had already started",
      ],
      answer: 0,
      explain: "A pause holds every capability call and ask before it is made, whether the event started before the pause or after it. Nothing is lost: resume lets the call go on.",
    },
  ],
};

export const controlsCodeDoc: LessonDoc = {
  lead: "The agent's type lists, cancels, retries and drops its events that haven't ended, before start and while it runs. That needs the capability Agents.",
  simple: <>An agent&apos;s folder holds its unfinished work, like an inbox. These methods let a program look in the inbox and take a letter out, even before the agent starts.</>,
  minutes: 4,
  before: ["agents/controlling-agents"],
  body: (
    <>
      <P>
        Each event of a durable agent has an id, its agent&apos;s name and its number: <C>RefundBot-17</C>. In code an
        event is an <C>AgentEvent</C> from <C>std.agents</C>, with its <C>id</C>, its <C>handler</C>, its{" "}
        <C>state</C> and how many times it <C>starts</C> without finishing.
      </P>
      <Table
        header={["Method", "Does"]}
        rows={[
          ["`RefundBot.unfinished()`", "The events that haven't ended, those waiting for a person and those set aside too, oldest first"],
          ["`RefundBot.status()`", "Whether it is paused and by whom, and its unfinished, waiting and set-aside events"],
          ["`RefundBot.cancel(id, by:, reason:)`", "Ends event `id` for good: each of its later calls is refused"],
          ["`RefundBot.retry(id, by:)`", "Puts a set-aside event back, for the next start"],
          ["`RefundBot.drop(id, by:)`", "Deletes a set-aside event"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>They read and change the agent&apos;s folder, so they work before <C>start</C>, and while this program or another runs the agent.</li>
        <li>They fail with <C>AgentError</C>: <C>NotFound(id)</C> when no event is in that state, <C>Failed(message)</C> when the folder can&apos;t be read or written.</li>
        <li>An agent with no folder, and any agent under <C>kavach test</C> or in a dry run, keeps nothing: <C>unfinished()</C> is empty.</li>
      </ul>
      <H2>Who may call them</H2>
      <P>
        They need the built-in capability <C>Agents</C>. <C>main</C> has every capability, so it may call them as
        they are. A <C>pub</C> function must say so, and the message names the call as you wrote it:
      </P>
      <Ex name="agents/controls-needs-agents.fails" />
      <P>An agent&apos;s <C>can</C> may never list it, so an agent can&apos;t cancel its own events or lift its own pause:</P>
      <Ex name="agents/controls-not-in-can.fails" />
      <SrcRef file={SPEC} label="spec 8.11 · who may control an agent" />
    </>
  ),
};

export const controlsCliDoc: LessonDoc = {
  lead: "kavach agents lists a project's agents and pauses, resumes, cancels, retries or drops their events, whether a program runs them or not.",
  simple: <>The command line is the remote control for agents: anyone who may write the agent&apos;s folder can press pause, without touching the program.</>,
  minutes: 4,
  before: ["agents/controlling-agents"],
  body: (
    <>
      <P>
        Here the power goes out half way through a refund. A person looks at what is left, pauses the agent while
        checking, then resumes it. The next run goes on with the refund:
      </P>
      <CodeBlock code={story.files[0].code} file="src/main.kav" />
      <Terminal session={story.output ?? ""} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>--as</C> names who gives the control, and is required. It goes to the audit log, with the reason.</li>
        <li>A running program sees a pause or a cancel at the agent&apos;s next call.</li>
        <li><C>bot.wait()</C> waits until the event that went on has ended: <Link href="/docs/agents/durable-agents/#waiting-for-what-goes-on">Durable Agents</Link>.</li>
      </ul>
      <Table
        header={["Command", "Does"]}
        rows={[
          ["`kavach agents list`", "Each agent: paused or not, and its unfinished, waiting and set-aside events, with their ids"],
          ["`kavach agents pause <Agent> --as <name> [--reason <text>]`", "Pauses the agent, and keeps it paused after a restart"],
          ["`kavach agents resume <Agent> --as <name>`", "Resumes it"],
          ["`kavach agents cancel <id> --as <name> [--reason <text>]`", "Ends event `id` for good"],
          ["`kavach agents retry <id> --as <name>`", "Puts a set-aside event back"],
          ["`kavach agents drop <id> --as <name>`", "Deletes a set-aside event"],
        ]}
      />
      <H2>Cancelling an event</H2>
      <P>A cancelled event never goes on. The same program, with the refund cancelled before the second run:</P>
      <Terminal session={cancelled.output ?? ""} />
      <SrcRef file={SPEC} label="spec 8.11 · the command line" />
    </>
  ),
};

export const lifecycleDoc: LessonDoc = {
  lead: "An agent can handle its own lifecycle: on agent.restarted, agent.set_aside, agent.paused, agent.resumed and agent.stopped.",
  simple: <>These are notes the agent gets about itself: &quot;you were restarted, and this was left over&quot;. It can act on them, such as telling a person.</>,
  minutes: 3,
  before: ["agents/controlling-agents"],
  body: (
    <>
      <P>Here the agent hears, at the next start, what is left over from the power cut, before it goes on:</P>
      <CodeBlock code={events.files[0].code} file="src/main.kav" />
      <Terminal session={events.output ?? ""} />
      <Table
        header={["Event", "Runs", "Parameters"]}
        rows={[
          ["`agent.restarted`", "When `start` finds unfinished events, before they go on", "`unfinished: [AgentEvent]`"],
          ["`agent.set_aside`", "Once for each event `start` sets aside", "`event: AgentEvent`"],
          ["`agent.paused`", "Just before `bot.pause()` holds the agent", "`by: String, reason: String`"],
          ["`agent.resumed`", "Just after `bot.resume()`", "`by: String`"],
          ["`agent.stopped`", "Just before `bot.stop()`", "`by: String`"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each is optional, and takes exactly the parameters shown. Another name after <C>agent.</C> is a compile error.</li>
        <li>It is an event like any other: its calls go through <C>can</C>, limits and approvals, and it is journaled. Printing needs <C>Console</C> in <C>can</C>, as here.</li>
        <li>A control from the command line runs none of them; it is in the audit log.</li>
        <li>Your own event names can&apos;t hold a dot, so an agent may have its own <C>on paused</C> too.</li>
      </ul>
      <Note>One that fails is written to the audit log. It doesn&apos;t stop the agent, and <C>start</C> goes on.</Note>
      <SrcRef file={SPEC} label="spec 8.11 · lifecycle events" />
    </>
  ),
};
