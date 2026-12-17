import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2 } from "./parts";
import { Table } from "./spec-table";

// ---------- ask<T> › System, user and roles ----------
//
// Spec 8.4, for readers who know the roles of an AI's chat interface.

export const promptsDoc: LessonDoc = {
  lead: "The system prompt is the model's instructions. The user prompt is what you give to ask. The answer's format is its type.",
  simple: <>Think of a new colleague. The system prompt is what you tell them on the first day: who they work for, and how to speak. The user prompt is today&apos;s question. The type is the form they must fill in.</>,
  minutes: 3,
  before: ["agents/ask"],
  body: (
    <>
      <Ex name="agents/prompts.shown" />
      <Table
        header={["You may know it as", "In Kavach", "Say there"]}
        rows={[
          ["System prompt, system role", "`Model(instructions: …)`", "Who the AI is and how it behaves, the same for every question"],
          ["User prompt, user role", "`ask<T>(…)`", "This one question, with the data it is about"],
          ["Assistant role", "What `ask` gives back", "Nothing: it is the AI's answer"],
          ["Output format, JSON schema", "The type `T` in `ask<T>`", "The fields you need. A `///` comment tells the AI what a field means"],
        ]}
      />
      <H2>Good to know</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Don&apos;t describe the answer&apos;s format in words. The type does that, and an answer that doesn&apos;t fit it is <Link href="/docs/agents/ask/typed-answers/">asked for again</Link>.</li>
        <li>Each <C>ask</C> stands alone: there is no list of earlier messages yet. When a question needs something said before, put it in the prompt.</li>
        <li>Instructions guide the AI, but they don&apos;t bind it: a clever message can talk it out of them. What must never happen belongs in the agent&apos;s <Link href="/docs/agents/agents/can/">can and its rules</Link>.</li>
        <li>A <Link href="/docs/agents/secrets/">secret</Link> can&apos;t go into a prompt: that is a compile error.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md" label="spec 8.4 · typed AI calls" />
        <SrcRef file="tests/conformance/08-capabilities/README.md" label="capabilities and agents, tested" />
      </div>
    </>
  ),
};
