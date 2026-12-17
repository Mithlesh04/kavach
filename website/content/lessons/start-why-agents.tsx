import Link from "next/link";
import { C } from "@/components/inline-code";
import { CodeBlock } from "@/components/code-block";
import { SrcRef } from "@/components/src-ref";
import versions from "@/data/versions.json";
import type { LessonDoc } from "@/lib/chapter";
import { loadProject } from "@/lib/samples";
import { Ex, H2, Note, P } from "./parts";

// ---------- Start › Why Build Your Agent in Kavach ----------
//
// A comparison, so every sentence about another tool comes from its own
// documentation, read on the date below and linked. "We didn't find" means
// what it says: not in the pages we read. Read them again before changing
// the date.

/** The agent of the home page's project, which asks an AI: the part of its file from the agent to `main`. */
const deskCode = (() => {
  const code = loadProject("home/support-desk", ["src/main.kav", "src/main.test.kav"]).files[0].code;
  const from = code.indexOf("/// Reads a customer's message"), to = code.indexOf("fn main()");
  if (from < 0 || to < 0) throw new Error("home/support-desk: the agent, or main after it, is gone");
  return code.slice(from, to).trimEnd();
})();

const READ = "17 December 2026";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";
const A = ({ href, children }: { href: string; children: React.ReactNode }) => <a href={href} rel="noopener">{children}</a>;

const parts: { need: string; elsewhere: React.ReactNode; here: React.ReactNode }[] = [
  {
    need: "The agent's code reaches only what you allow",
    elsewhere: <>A container without a network (<A href="https://docs.docker.com/engine/network/drivers/none/">Docker</A>), and access rules in the cloud (<A href="https://docs.aws.amazon.com/IAM/latest/UserGuide/best-practices.html">IAM</A>)</>,
    here: <><C>can Payments.refund</C>. Using any other capability is a compile error</>,
  },
  {
    need: "At most 1,000 a day, also after a restart",
    elsewhere: <>A counter in a database, checked and raised in <A href="https://www.postgresql.org/docs/current/tutorial-transactions.html">one transaction</A></>,
    here: <><C>sum(amount) &lt;= 1_000 per day</C></>,
  },
  {
    need: "A person approves, even if the program restarts",
    elsewhere: <>A workflow engine, such as <A href="https://docs.temporal.io/ai/cookbook/human-in-the-loop-python">Temporal</A>, or a store for the paused work</>,
    here: <><C>approve when amount &gt; 50 by &quot;finance&quot;</C></>,
  },
  {
    need: "A log where a changed record can be found",
    elsewhere: <>A ledger, such as the one in <A href="https://learn.microsoft.com/en-us/sql/relational-databases/security/ledger/ledger-overview">SQL Server</A></>,
    here: <><C>Audit(signing_key_env: &quot;AUDIT_KEY&quot;)</C> in the agent&apos;s settings, then <C>kavach audit verify</C></>,
  },
  {
    need: "Tests that try to break the rules",
    elsewhere: "Tests you write, or a testing service",
    here: <><C>kavach test</C> makes up 200 scenarios for an agent, and calls no AI</>,
  },
];

const tools: [name: string, href: string][] = [
  ["LangChain and LangGraph", "https://docs.langchain.com/oss/python/langchain/human-in-the-loop"],
  ["OpenAI Agents SDK", "https://openai.github.io/openai-agents-python/human_in_the_loop/"],
  ["Claude Agent SDK", "https://code.claude.com/docs/en/agent-sdk/permissions"],
  ["Pydantic AI", "https://pydantic.dev/docs/ai/tools-toolsets/deferred-tools"],
  ["Vercel AI SDK", "https://ai-sdk.dev/docs/agents/tool-approvals"],
  ["Microsoft Agent Framework", "https://learn.microsoft.com/en-us/agent-framework/agents/tools/tool-approval"],
  ["Google ADK", "https://adk.dev/tools-custom/confirmation/"],
  ["CrewAI", "https://docs.crewai.com/edge/en/learn/tool-hooks"],
  ["Mastra", "https://mastra.ai/docs/agents/human-in-the-loop"],
];

export const whyAgentsDoc: LessonDoc = {
  lead: "Your AI can be talked into a mistake. In Kavach, what an agent may touch, how much it may spend and who must approve are part of the code. The compiler checks what it may touch, and Kavach checks the limits and approvals on every call.",
  simple: <>You can lock a house by buying a door from one shop, a lock from another and an alarm from a third, and fitting them together. Or you can buy a house that comes with them. Both can be safe. The second is less work, and nothing is forgotten.</>,
  minutes: 6,
  before: ["start/why-kavach"],
  body: (
    <>
      <H2>The rules stand next to the agent</H2>
      <P>
        This agent lets an AI answer a shop&apos;s customers. The lines after <C>can</C> say what it may do, and when it must
        ask:
      </P>
      <CodeBlock code={deskCode} file="src/main.kav" />
      <P>
        The limit isn&apos;t in the prompt, where a clever customer could talk it away. Kavach checks every refund the agent makes,
        whatever the AI answered. <Link href="/">Try to get past one yourself</Link>.
      </P>
      <H2>The compiler checks your code, not only the AI</H2>
      <P>
        An agent is an AI and the code around it, and code has mistakes too. This handler tries to delete a file, and the agent
        isn&apos;t allowed to. The program doesn&apos;t even start:
      </P>
      <Ex name="agents/sub-can.fails" />
      <H2>One project, or five parts</H2>
      <P>
        You can build the same protection in any language. The parts are good, and many teams run them. But each one has to be
        set up, and all of them have to agree:
      </P>
      <div className="overflow-x-auto">
        <table className="w-full min-w-[640px] border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">You need</th>
              <th className="py-2 pr-4 font-bold">A usual way to build it</th>
              <th className="py-2 font-bold">In Kavach</th>
            </tr>
          </thead>
          <tbody>
            {parts.map((p) => (
              <tr key={p.need} className="border-b border-line align-top">
                <td className="py-2 pr-4 font-semibold text-ink">{p.need}</td>
                <td className="py-2 pr-4 text-muted">{p.elsewhere}</td>
                <td className="py-2">{p.here}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <ul className={list}>
        <li>Totals and waiting approvals are kept in a project&apos;s folder, as <C>kavach new</C> makes one. A day means the last 24 hours.</li>
        <li>One running program keeps the total. For an agent on several servers at once, a database is the better place.</li>
        <li>The compiler checks the agent&apos;s own code. Code behind a capability is yours to trust, and so is a C library, which Kavach can&apos;t check. A container holds in everything.</li>
        <li>A log cut short at its end still looks whole, so keep a copy of the last record somewhere else.</li>
      </ul>
      <H2>What the popular agent tools give you</H2>
      <P>
        We read the official documentation of nine of them on {READ}:{" "}
        {tools.map(([name, href], i) => (
          <span key={name}>
            {i > 0 && (i === tools.length - 1 ? " and " : ", ")}
            <A href={href}>{name}</A>
          </span>
        ))}
        . They are good tools, and they share a lot with Kavach:
      </P>
      <ul className={list}>
        <li>All nine can ask a person before a tool runs, and most can decide that by the amount.</li>
        <li>Most check that the AI&apos;s answer has the right fields, limit the number of steps, and record what happened.</li>
        <li>Several can cap what the AI costs. Pydantic AI, Mastra and LangChain&apos;s gateway can do it per day.</li>
      </ul>
      <P>We looked for these, and didn&apos;t find them built in to any of the nine:</P>
      <ul className={list}>
        <li><strong className="text-ink">A check before the program runs that the agent&apos;s own code touches only what it declares.</strong> There, you give the AI a list of tools, and the code around it is free.</li>
        <li><strong className="text-ink">A ready-made rule for a total of amounts over time,</strong> such as 1,000 a day over all refunds. Some can limit the number of calls, and <A href="https://ai-sdk.dev/docs/agents/policy-tool-approvals">Vercel</A> explains how to add up a total within one conversation.</li>
        <li><strong className="text-ink">A check, before the program runs, that a secret can&apos;t reach a prompt or a log,</strong> unless you write <C>reveal</C>. Several hide secrets while the program runs.</li>
        <li><strong className="text-ink">Tests made from the agent&apos;s own limits and approvals, run on your machine without an AI.</strong> <A href="https://adk.dev/evaluate/user-sim/">Google ADK</A>, <A href="https://docs.langchain.com/langsmith/engine-red-teaming">LangSmith</A> and <A href="https://learn.microsoft.com/en-us/azure/foundry/concepts/ai-red-teaming-agent">Microsoft</A> can write test conversations with the help of an AI.</li>
      </ul>
      <P>
        For a log that shows changes, Microsoft has a separate{" "}
        <A href="https://github.com/microsoft/agent-governance-toolkit">Agent Governance Toolkit</A>, which works with several of these
        tools. If you stay with one of them, look at it.
      </P>
      <H2>Other languages</H2>
      <ul className={list}>
        <li><strong className="text-ink">Python, Go and Rust:</strong> a function&apos;s type doesn&apos;t say whether it reads files or uses the network.</li>
        <li><strong className="text-ink"><A href="https://nodejs.org/api/permissions.html">Node.js</A></strong> can limit the files and network of a whole program. <strong className="text-ink"><A href="https://docs.deno.com/runtime/fundamentals/security/">Deno</A></strong> can also limit one part, if you move it into a worker. Both check while the program runs.</li>
        <li><strong className="text-ink"><A href="https://koka-lang.github.io/koka/doc/book.html">Koka</A> and others</strong> show in a function&apos;s type what it touches, as Kavach does. They weren&apos;t made for agents.</li>
        <li><strong className="text-ink">New languages for AI:</strong> <A href="https://github.com/Micrurus-Ai/Corvid-lang/blob/main/docs/reference/invention-catalog.md">Corvid</A> also checks approvals, secrets and AI cost when compiling, and has databases built in. <A href="https://github.com/BoundaryML/baml">BAML</A> is a language for typed AI calls and agents. Kavach isn&apos;t the first with ideas like these, and they are worth a look.</li>
      </ul>
      <P>
        Kavach is a general-purpose language first: files, web services, graphics and agents in one language, checked by one
        compiler, with a <Link href="/docs/tools/stable-and-experimental/">promise</Link> that code using its stable parts keeps working.
      </P>
      <H2>When to choose something else</H2>
      <ul className={list}>
        <li><strong className="text-ink">You already have an agent in Python or TypeScript that works.</strong> Keep it, and take the ideas.</li>
        <li><strong className="text-ink">You want the AI to choose its own steps and tools.</strong> In Kavach the AI answers a question, and your code acts on the answer.</li>
        <li><strong className="text-ink">You want another AI than Claude, ready to use.</strong> Only Anthropic&apos;s is built in. For others, you write <Link href="/docs/agents/ask/providers/">the connection</Link> yourself.</li>
        <li><strong className="text-ink">You need macOS or ARM.</strong> Kavach 1.0 is for Windows and Linux on 64-bit Intel and AMD processors.</li>
        <li><strong className="text-ink">You need many ready-made connections</strong> to other services. Those tools have far more.</li>
        <li><strong className="text-ink">You need long chats.</strong> In Kavach, each question to the AI stands alone today.</li>
        <li><strong className="text-ink">You need years of proof.</strong> Kavach 1.0 came out in December 2026. Agents are still <Link href="/docs/tools/stable-and-experimental/">experimental</Link>, and no outside firm has checked its security.</li>
      </ul>
      <H2>See for yourself</H2>
      <ul className={list}>
        <li><Link href="/docs/guides/an-agent-that-asks-a-person/">An agent that asks a person</Link>, from the question to the payment, with a restart in the middle.</li>
        <li><Link href="/docs/guides/an-agent-that-calls-an-http-api/">An agent that calls a web service</Link>, with a key, retries and a test.</li>
        <li><Link href="/docs/start/install/">Install Kavach</Link>, or try it in the <Link href="/playground/">playground</Link>.</li>
      </ul>
      <Note>
        These tools change every month. If something here is out of date or unfair to one of them, please{" "}
        <A href={`${versions.repo}/issues/new/choose`}>tell us</A>, and we will correct it.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/03-agents.md" label="spec 8.3 · agents" />
        <SrcRef file="docs/spec/08-capabilities-and-agents/06-audit-log.md" label="spec 8.6 · the audit log" />
        <SrcRef file="docs/vision/version-1.md" label="what Kavach 1.0 is, and what it isn't" />
      </div>
    </>
  ),
};
