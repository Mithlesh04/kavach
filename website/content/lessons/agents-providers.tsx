import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specBlockWith } from "@/lib/spec-tables";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- ask<T> › Providers ----------

const SPEC_84 = "08-capabilities-and-agents/04-typed-ai-calls.md";

export const providersDoc: LessonDoc = {
  lead: "A provider is how ask speaks to one AI service's API. It is a Kavach interface that only translates; the runtime keeps the key, sends, retries and keeps the limits.",
  simple: <>A provider is like an interpreter at a meeting. It turns your question into the other side&apos;s language, and their answer back into yours. It never holds your wallet and never makes the call itself: Kavach does that, the same way for every provider.</>,
  minutes: 7,
  before: ["agents/ask/when-the-ai-fails", "types/interfaces"],
  body: (
    <>
      <P>
        Every <C>Model</C> has a provider: <C>Anthropic()</C> from <C>std.ai</C>, unless it names another with{" "}
        <C>provider:</C>. A provider is a Kavach interface, so a program or a package can write one. A new provider, or
        a change in a provider&apos;s API, needs new Kavach code, not a new Kavach release.
      </P>
      <H2>The interface and its types</H2>
      <CodeBlock code={specBlockWith(SPEC_84, "8.4", "pub interface Provider")} file="std.ai, as spec 8.4 gives it" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>check</C> says which settings of a <C>Model</C> the provider can&apos;t take. It runs when the program is built (below).</li>
        <li><C>key_variable</C> names the variable holding the key, when the <C>Model</C> names none in <C>api_key_env</C>.</li>
        <li><C>auth</C> says where the key goes in a request. The runtime puts it there.</li>
        <li><C>request</C> writes the request for one <C>ask</C>: once for the first try, with <C>strict: false</C>, and once more for each try after an answer that isn&apos;t a valid <C>T</C>, with <C>strict: true</C>.</li>
        <li><C>read</C> is called for every reply, whatever its status. It says what the reply means: an <C>Answer</C>, a refusal, an answer cut off, or a <C>Problem</C> of some kind.</li>
        <li><C>price</C> gives the price of a model&apos;s tokens, or <C>none</C> when it isn&apos;t known. It runs when the program is built, as <C>check</C> does (<Link href="/docs/agents/ask/usage-and-cost/">usage and cost</Link>).</li>
        <li><C>count_request</C> writes the call that counts a prompt&apos;s tokens, or gives <C>none</C> when the provider has none; <C>read_count</C> reads the count from its reply; <C>estimate</C> counts without the network, or gives <C>none</C> (<Link href="/docs/agents/ask/counting-tokens/">counting tokens</Link>).</li>
      </ul>
      <H2>A provider only translates</H2>
      <P>
        A provider&apos;s methods are plain functions. They use no capabilities, so provider code can&apos;t send anything
        itself. The runtime does everything else, for every provider alike:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It reads the key and puts it where <C>auth</C> says, so provider code never holds it.</li>
        <li>It sends the request, waits, retries, keeps the gates, applies <C>limit Ai</C>, and writes the journal and the audit log.</li>
        <li>A dry run or a test calls no provider method, unless the test <Link href="/docs/errors/testing/test-blocks/#asking-a-real-model">asks a real model</Link> with <C>with Ai = real</C> and <C>kavach test --real-ai</C>.</li>
      </ul>
      <P>
        So a request is only a value. Here is the one <C>Anthropic()</C> writes for a <C>Model</C>. The key is not in it:{" "}
        <C>auth</C> only says it goes in the <C>x-api-key</C> header.
      </P>
      <Ex name="agents/provider-request" />
      <P>
        <C>read</C> turns a reply into what it means, not into what its status says. Here <C>Anthropic()</C> reads
        replies written by hand, so nothing is sent. The cached input tokens are added into <C>input</C>, and{" "}
        <C>retry-after</C> becomes the wait:
      </P>
      <Ex name="agents/provider-reads" />
      <P>
        Which kinds are sent again, and the <C>AiError</C> each one becomes:{" "}
        <Link href="/docs/agents/ask/when-the-ai-fails/">When the AI fails</Link>. A count a reply doesn&apos;t have is{" "}
        <C>none</C>, never a made-up number.
      </P>
      <H2>Changing one part</H2>
      <P>
        An interface&apos;s methods have no default bodies. So a program changes one part of a provider by wrapping it
        and passing the other methods on. This gateway adds a header and reads its key from its own variable:
      </P>
      <Ex name="agents/provider-gateway" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The request goes to the <C>Model</C>&apos;s <C>api_url</C>, with the path Anthropic&apos;s API uses.</li>
        <li>The key will come from <C>SHOP_GATEWAY_KEY</C>, and still goes in <C>x-api-key</C>.</li>
        <li><C>main</C> only calls the methods to show what they give. A program just uses <C>gateway()</C> as an agent&apos;s <C>model</C>, or in <C>ask&lt;T&gt;(prompt, model: gateway())</C>.</li>
      </ul>
      <H2>check runs when the program is built</H2>
      <P>
        The compiler runs <C>check</C> on each <C>Model</C> the program writes, with its provider. Each text it gives is
        a compile error at that <C>Model</C>. A server on this machine that takes no stop text says so:
      </P>
      <Ex name="agents/provider-check.fails" />
      <P>
        <C>Anthropic()</C>&apos;s own <C>check</C> refuses <C>thinking: false</C> on <C>claude-opus-5-5</C>, and with{" "}
        <C>effort</C> above <C>High</C>. A <C>check</C> that panics is a compile error that says so.
      </P>
      <P>
        A <C>Model</C>&apos;s provider is worked out when the program is built, like the rest of the <C>Model</C>: a
        type&apos;s constructor written with plain values (<C>Anthropic()</C>,{" "}
        <C>Gateway(base: Anthropic())</C>), a <C>const</C> set to one, or a call of a function with no parameters that
        gives one. Anything else is a compile error.
      </P>
      <H2>Signing AWS requests</H2>
      <P>
        A provider for an AWS service, such as Bedrock, gives <C>Auth.AwsSignature(service:, region:)</C>. The runtime
        signs each request with AWS Signature Version 4, as AWS&apos;s own libraries do, so provider code never holds
        the secret:
      </P>
      <CodeBlock code={specBlockWith(SPEC_84, "8.4", "type Bedrock: Provider")} file="std.ai, as spec 8.4 gives it" />
      <P>The credentials come from the first of these that has them, as AWS&apos;s own libraries find them:</P>
      <ol className="m-0 flex list-decimal flex-col gap-1.5 pl-5">
        <li>
          AWS&apos;s standard variables, <C>AWS_ACCESS_KEY_ID</C> and <C>AWS_SECRET_ACCESS_KEY</C>, and{" "}
          <C>AWS_SESSION_TOKEN</C> for short-term credentials, looked up as a key is. When <C>AWS_ACCESS_KEY_ID</C> is
          set, the secret must be too, or the call fails with <C>NoKey(variable: &quot;AWS_SECRET_ACCESS_KEY&quot;)</C>.
        </li>
        <li>
          A profile in AWS&apos;s shared files: the one <C>AWS_PROFILE</C> names, else <C>default</C>. It is{" "}
          <C>[name]</C> in the credentials file (<C>AWS_SHARED_CREDENTIALS_FILE</C>, else <C>.aws/credentials</C> in
          the home folder) and <C>[profile name]</C> in the config file (<C>AWS_CONFIG_FILE</C>, else{" "}
          <C>.aws/config</C>). Its <C>aws_access_key_id</C>, <C>aws_secret_access_key</C> and{" "}
          <C>aws_session_token</C> are the credentials; a setting in both files is the credentials file&apos;s.
        </li>
      </ol>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>With neither, the call fails with <C>NoKey(variable: &quot;AWS_ACCESS_KEY_ID&quot;)</C>. Nothing is sent.</li>
        <li>
          A profile that neither file has, one with a key but no secret, one that gets its credentials another way
          (<C>role_arn</C>, <C>credential_process</C>, single sign-on, a web identity), and a file that can&apos;t be
          read fail the call with <C>BadKey</C>, saying which, without the file&apos;s path:{" "}
          <C>the AWS profile &quot;dev&quot; that AWS_PROFILE names is in neither AWS file (spec 8.4)</C>.
        </li>
        <li>Each try is signed again just before it is sent, so a call that waited or was sent again has a fresh signature. A request sent elsewhere by <C>KAVACH_AI_URL</C> is signed for where it actually goes.</li>
        <li>The secret and the signature never appear in an error, the journal or the audit log.</li>
      </ul>
      <P>The service and the region are letters, digits and <C>-</C>. Anything else fails the call before any variable is read, so nothing is sent:</P>
      <Ex name="agents/aws-region" />
      <H2>Google access tokens</H2>
      <P>
        A provider for a Google Cloud service, such as Vertex AI, gives <C>Auth.GoogleToken(scope:)</C>. The runtime
        gets an access token from the credentials Google&apos;s own libraries would find (&quot;Application Default
        Credentials&quot;), and sends it as <C>authorization: Bearer …</C>. Provider code never holds the credentials
        or the token:
      </P>
      <CodeBlock code={specBlockWith(SPEC_84, "8.4", "type Vertex: Provider")} file="std.ai, as spec 8.4 gives it" />
      <P>The credentials are looked for in this order, for each call:</P>
      <ol className="m-0 flex list-decimal flex-col gap-1.5 pl-5">
        <li>The file the variable <C>GOOGLE_APPLICATION_CREDENTIALS</C> names. When the <C>Model</C> has an <C>api_key_env</C>, the file that variable names instead, and nothing else is looked at, so two accounts can be used at once.</li>
        <li><C>gcloud</C>&apos;s default file, which <C>gcloud auth application-default login</C> writes.</li>
        <li>The metadata server of a Google machine (Compute Engine, GKE, Cloud Run). Whether it is there is asked once a run, and it must answer within 2 seconds.</li>
      </ol>
      <P>A file can be one of four kinds, told apart by its <C>&quot;type&quot;</C>:</P>
      <ModuleTable file={SPEC_84} number="8.4" first={'`"type"`'} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>With none of them, the call fails with <C>NoKey</C>. A file that isn&apos;t there, can&apos;t be read or can&apos;t be used fails it with <C>BadKey</C>, saying which, without its path. Nothing is sent.</li>
        <li>A user&apos;s token has the scopes the user agreed to at login, not <C>scope</C>.</li>
        <li>A token is kept for the run, and fetched again 5 minutes before it ends. Calls that need one at the same time wait for one fetch. A token the provider refuses with a 401 is no longer kept, so the next try or call fetches a new one.</li>
        <li>A failed fetch fails the try as the provider&apos;s trouble would: a bad key is <C>BadKey</C>, a busy server <C>RateLimited</C> or <C>Overloaded</C>, and so on. The keys, secrets and tokens never appear in an error, the journal or the audit log.</li>
      </ul>
      <P>
        An <C>external_account</C> file (workload identity federation) says where its subject token comes from, in its{" "}
        <C>credential_source</C>:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A <C>file</C>, or a <C>url</C> fetched with <C>GET</C> and the <C>headers</C> given.</li>
        <li>
          A program (<C>executable</C>), run only when the variable{" "}
          <C>GOOGLE_EXTERNAL_ACCOUNT_ALLOW_EXECUTABLES</C> is <C>1</C>; otherwise the call fails with <C>BadKey</C> and
          nothing runs. The command runs without a shell, and must print Google&apos;s reply within its{" "}
          <C>timeout_millis</C> (30 seconds unless the file says).
        </li>
        <li>
          AWS (<C>&quot;environment_id&quot;: &quot;aws1&quot;</C>), from AWS&apos;s variables or the machine&apos;s
          role. AWS&apos;s profiles are not read here, as Google&apos;s libraries don&apos;t read them.
        </li>
        <li>
          The file&apos;s <C>client_id</C> and <C>client_secret</C> go to Google&apos;s token server, or else a
          workforce pool&apos;s <C>workforce_pool_user_project</C>, as Google&apos;s libraries send them.
        </li>
      </ul>
      <P>An empty scope fails the call before any variable or file is read:</P>
      <Ex name="agents/google-scope" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md" line={254} label="spec 8.4 · Google access tokens" />
        <SrcRef file="runtime/net/src/ai/google_creds.rs" line={95} symbol="pub(crate) fn find" label="where the credentials are found" />
        <SrcRef file="runtime/net/src/ai/google.rs" line={112} symbol="pub(crate) fn forget" label="a refused token dropped" />
        <SrcRef file="runtime/net/src/ai/aws_creds.rs" line={16} symbol="pub(crate) fn find" label="where AWS credentials are found" />
        <SrcRef file="runtime/net/src/ai/tests/aws_profiles.rs" label="AWS profiles, tested" />
        <SrcRef file="runtime/net/src/ai/tests/google_federation.rs" label="federation sources, tested" />
        <SrcRef file="runtime/net/src/ai/tests/google_sources.rs" line={77} symbol="credentials_are_found_in_googles_order" label="the order, tested" />
        <SrcRef file="runtime/net/src/ai/tests/google_sources.rs" line={184} symbol="the_kinds_of_file_are_read_and_bad_ones_say_why" label="the kinds of file, tested" />
        <SrcRef file="runtime/net/src/ai/tests/google_sources.rs" line={259} symbol="a_users_refresh_token_is_posted_and_a_forgotten_token_fetched_again" label="a refused token, tested" />
      </div>
      <H2>Trust the providers you use</H2>
      <Note>
        The key goes to the address in the provider&apos;s request. So a package&apos;s provider decides where your key is
        sent, as a package&apos;s code does with any secret it is given. Use providers from packages you trust.
      </Note>
      <H2>The other providers</H2>
      <P>
        Only <C>Anthropic()</C> ships with Kavach. The other providers are packages, each in a repository of its
        own: OpenAI-shaped Chat Completions (OpenAI, Azure, Ollama, llama.cpp, vLLM), OpenAI&apos;s Responses API,
        Gemini, Bedrock, and Vertex for Google&apos;s own models. They are kept locally for now, not yet published.
        Until they are, a service that speaks Anthropic&apos;s API is reached through <C>api_url</C>.
      </P>
      <H2>Not built yet</H2>
      <P>Decision 0140 sets how each of these will work, but none works today:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>In the Vertex package, not in Kavach: <C>responseFormat</C> and Claude on Vertex.</li>
        <li>For <C>Auth.GoogleToken</C>, domain-wide delegation (a <C>sub</C>).</li>
        <li>For <C>Auth.AwsSignature</C>, credentials from roles: the instance metadata service, containers, web identity, single sign-on, and <C>role_arn</C> or <C>credential_process</C> in a profile. Only the variables and the profiles above are read.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md" label="spec 8.4 · Providers" />
        <SrcRef file="docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md" line={476} label="spec 8.4 · the other providers" />
        <SrcRef file="docs/decisions/0140-ai-providers.md" label="decision 0140" />
        <SrcRef file="stdlib/ai/ai.kav" line={115} symbol="pub interface Provider" label="std.ai: Provider, as declared" />
        <SrcRef file="stdlib/ai/anthropic.kav" line={13} symbol="pub type Anthropic" label="std.ai: Anthropic" />
        <SrcRef file="tests/conformance/08-capabilities/a-provider-wraps-another.kav" label="test: a provider wraps another" />
        <SrcRef file="tests/conformance/08-capabilities/anthropic-reads-each-kind-of-trouble.kav" label="test: each kind of trouble read" />
        <SrcRef file="tests/conformance/08-capabilities/a-providers-check-refuses-a-model.kav" label="test: check refuses a model" />
        <SrcRef file="tests/conformance/08-capabilities/aws-signature-scopes-are-plain-names.kav" label="test: AWS service and region" />
        <SrcRef file="tools/cli/tests/ai_providers.rs" line={163} symbol="a_programs_own_provider_translates_and_the_runtime_sends" label="test: a program's own provider, end to end" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>A provider from a package writes the request for each <C>ask</C>. Who reads the API key and puts it in the request?</>,
      options: [
        "The runtime, where the provider's auth says",
        "The provider's request method",
        "The program, before each ask",
      ],
      answer: 0,
      explain: "A provider only translates. The runtime reads the key and puts it where auth says, so provider code never holds it.",
    },
    {
      type: "choice",
      prompt: <>Your company&apos;s gateway needs one more header on every request. What do you write?</>,
      options: [
        "A type that implements Provider, wraps Anthropic, changes request and passes the other methods on",
        "A new Kavach release",
        "A setting in kavach.toml",
      ],
      answer: 0,
      explain: "An interface's methods have no default bodies, so you wrap the provider and pass the methods you don't change to it.",
    },
  ],
};
