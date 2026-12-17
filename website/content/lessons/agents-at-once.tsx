import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Running an Agent › Agents and tasks, cores, programs ----------
//
// Spec 8.8 (one agent, however often it is started, decision 0313), 8.5
// (one program per agent) and 9.1 (spawn).

const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const agentTasksDoc: LessonDoc = {
  lead: "An agent handles several events at once when you send them in tasks. Its limits hold for all of them together.",
  simple: <>One shop assistant with one purse. Three customers may be served at the same time, but the purse is the same, so all three together can&apos;t spend more than it holds.</>,
  minutes: 4,
  before: ["agents/running-an-agent", "concurrency/tasks"],
  body: (
    <>
      <H2>Several events at once</H2>
      <P>
        Put <C>spawn</C> before a call of the agent, and the program goes on while the agent works. Here three questions are
        under way together, and the agent may ask the shop only twice a day:
      </P>
      <Ex name="agents/at-once" />
      <P>Calls at the same time can&apos;t slip past a limit together: each is checked and counted as one step.</P>
      <H2>Which spawn</H2>
      <Table
        header={["Write", "Use it when the handler"]}
        rows={[
          ["`spawn bot.event()`", "Mostly waits: for an AI, a web service or a person. Most agents do"],
          ["`spawn cores bot.event()`", "Calculates for long. In a built program it can use another core"],
          ["`bot.event()`", "Should finish before the program goes on"],
        ]}
      />
      <Ex name="agents/on-cores.native" />
      <H2>Started twice is still one agent</H2>
      <P>
        Two places in a program may both call <C>start</C>. They get the same agent: one set of limits, one audit log, one
        count of events:
      </P>
      <Ex name="agents/start-twice" />
      <P>Give every <C>start</C> of an agent the same implementations: an event runs with those of the one it was sent through.</P>
      <H2>Several programs</H2>
      <ul className={list}>
        <li>An agent that keeps its work in a folder belongs to one running program. A second program that starts it waits up to 5 seconds, then stops with a message. See <Link href="/docs/agents/durable-agents/#one-program-per-agent">One program per agent</Link>.</li>
        <li>So let one program run the agent, and let others reach it over the network, as a <Link href="/docs/networks/http/serving/">web service</Link>.</li>
        <li>A stop in the middle is safe for calls made in tasks too: see <Link href="/docs/agents/durable-agents/#calls-made-at-the-same-time">Calls made at the same time</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/08-running-an-agent.md" label="spec 8.8 · running an agent" />
        <SrcRef file="docs/decisions/0313-an-agent-started-twice-is-one-agent.md" label="decision 0313 · why one agent" />
      </div>
    </>
  ),
};
