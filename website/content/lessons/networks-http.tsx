import Link from "next/link";
import { Explainer } from "@/components/explain/explainer";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { fileFigure, specBlockWith, specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, Syntax } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- HTTP ----------

// What spec 14.11 measured for http.serve on every core, read from its sentence.
const HTTP_DIR = "14-standard-library/11-http";
const HTTP_SPEC = `docs/spec/${HTTP_DIR}/README.md`;
const SERVER_SPEC = `docs/spec/${HTTP_DIR}/02-server.md`;
const LIMITS_FILE = `${HTTP_DIR}/07-limits-and-safety.md`;
const computes = () => fileFigure(SERVER_SPEC, /a handler that computes answered in ([\d.–]+ s instead of [\d.–]+ s on one core)/);
const idles = () => fileFigure(SERVER_SPEC, /one that does nearly nothing in ([\d–]+ ms instead of [\d–]+ ms)/);
/** Spec 14.11's table of what a form and its parts give. */
const formTable = () => {
  const t = specTables(`${HTTP_DIR}/03-forms-and-urls.md`, "14.11.3").find((x) => x.header[0] === "Written" && x.rows.some((r) => r[0].includes("form.next()")));
  if (!t) throw new Error("spec 14.11: no table of form.next()");
  return t;
};
const servedSetup = () => fileFigure(SERVER_SPEC, /measured on (Windows \(\d+ cores, \d+ clients making \d+ requests each on kept-open connections\))/);

export const httpDoc: LessonDoc = {
  lead: "std.http calls web APIs and serves them: HTTP/1.1, HTTP/2 and HTTP/3, written in Kavach itself.",
  simple: <>HTTP is how apps ask a website for something and get an answer back, like a customer at a shop counter. With <C>std.http</C>, your program can be the customer, the shop, or both.</>,
  minutes: 6,
  before: ["standard-library/json", "concurrency/tasks"],
  body: (
    <>
      <Ex name="http/sub-server" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>hello</C> is the handler: it takes a <C>Request</C> and gives a <C>Response</C>.</li>
        <li><C>net.listen(&quot;127.0.0.1:0&quot;)</C> lets the system pick a free port; <C>listener.address()</C> says which.</li>
        <li><C>spawn http.serve(…)</C> serves in a task of its own, and stops when <C>main</C> returns: a server can&apos;t be left running by mistake.</li>
        <li><C>http.get</C> calls it, here from the same program; a real client is any other program, in any language.</li>
      </ul>
      <H2>Every core at work</H2>
      <P>
        <C>http.serve</C> runs each connection in a task of its own, spawned with <C>spawn cores</C>, so in native
        code (<C>run --native</C> and <C>kavach build</C>) handlers run at once on every core. The interpreter
        (<C>kavach run</C>) answers them on one core, in turn, with the same responses.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A handler that computes answered in {computes()}.</li>
        <li>A handler that does nearly nothing answered in {idles()} on one core.</li>
        <li>Measured on {servedSetup()}.</li>
        <li>Handlers share nothing but what they reach through a <C>Shared</C> value or a channel. Each handler&apos;s printed lines come out in its own order, whole.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={HTTP_SPEC} label="spec 14.11 · serving" />
        <SrcRef file="tests/conformance/14-standard-library/http-serves-many-clients-on-every-core.kav" label="tested" />
      </div>
      <H2>Every function</H2>
      <ModuleTable file="14-standard-library/11-http/README.md" number="14.11" first="Function" />
      <Note>
        Network access needs the <C>Net</C> capability, so a <C>pub</C> function that calls an API says{" "}
        <C>uses Net</C>, and an agent must list it in its <C>can</C>: see{" "}
        <Link href="/docs/agents/capabilities/">Capabilities</Link>.
      </Note>
    </>
  ),
  deeper: (
    <>
      <P>
        HTTP is written in Kavach, on top of <C>std.net</C>: HTTP/1.1, HTTP/2 with its header compression, and HTTP/3
        over QUIC, for clients and <Link href="/docs/networks/http/serving-http-3/">servers</Link>. <C>https://</C>{" "}
        addresses go through TLS, offering HTTP/2 first. Programs that speak HTTP/2 or 3 themselves, as gRPC does, use
        the parts in <C>std.http.h2</C> and <C>std.http.h3</C>. Text from outside can never add a line to a request or
        a response: see <Link href="/docs/networks/http/safe-urls-and-headers/">Safe URLs and headers</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/11-http/README.md" label="spec 14.11 · std.http" />
        <SrcRef file="docs/decisions/0022-http2-and-http3.md" label="decision 0022" />
      </div>
    </>
  ),
  quiz: [
    {
      type: "choice",
      prompt: <>What happens to a server started with <C>spawn http.serve(…)</C> when the function that started it returns?</>,
      options: ["It is cancelled: tasks never outlive the function that started them", "It keeps running in the background", "The program waits for it forever"],
      answer: 0,
      explain: "A task belongs to the function that spawned it and is cancelled when that function returns (spec 9.2).",
    },
  ],
};

export const httpCallDoc: LessonDoc = {
  lead: "http.get and http.post call a URL and give its Response: the status, the headers and the body.",
  simple: <>Calling a URL is like posting a letter to an address and getting a reply. The reply says how it went (the status), carries notes on the envelope (the headers), and holds the letter itself (the body).</>,
  minutes: 3,
  body: (
    <>
      <Syntax code={'const page = try http.get("https://example.com/")\nprint(page.status)\nprint(page.body.text() ?? "")'} />
      <P>When a call can&apos;t work, the error says why. A refused connection and an address that isn&apos;t HTTP:</P>
      <Ex name="http/errors" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>Network(…)</C>: the connection failed, with the <C>NetError</C> inside.</li>
        <li><C>BadUrl</C>: not an <C>http://</C> or <C>https://</C> address.</li>
        <li><C>Status(code)</C>: the server answered, but not with success (from the JSON helpers).</li>
        <li><C>BadMessage</C>, <C>BadJson</C>: the answer was broken, or not the JSON you asked for.</li>
        <li><C>TooLarge(field, limit)</C>: the answer was larger than the client takes (below).</li>
      </ul>
      <Note>
        Every network wait has a time limit, so a server that stops answering can&apos;t hang your program: see{" "}
        <Link href="/docs/networks/sockets/timeouts/">Timeouts</Link>.
      </Note>
      <H2>Every status is an answer</H2>
      <P>
        <C>http.get</C>, <C>http.post</C> and <C>http.request</C> give the server&apos;s response whatever its status:
        a 404 or a 500 is a <C>Response</C>, so check <C>status</C>. They don&apos;t follow redirects: a 302 comes back
        as it is, with its <C>location</C> header. Only <C>get_json</C> and <C>post_json</C> fail on a status:
      </P>
      <Ex name="http/status" />
      <H2>Any method, any headers</H2>
      <P>
        <C>http.request(method, url, headers:, body:)</C> sends any method with the headers you give: a{" "}
        <C>PUT</C> or <C>DELETE</C>, a bearer token, basic auth, <C>if-none-match</C>:
      </P>
      <Ex name="http/request" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>host</C>, <C>content-length</C> and <C>connection</C> are the client&apos;s own, so ones you give are left out.</li>
        <li>It uses HTTP/2 when the server offers it with TLS, and HTTP/1.1 otherwise.</li>
        <li>On a <Link href="/docs/networks/http/sessions/">session</Link>, <C>s.request(method, path, …)</C> does the same on its connection.</li>
        <li>
          An <C>https://</C> server&apos;s certificate is checked as <Link href="/docs/networks/sockets/tls/">net.connect_tls</Link>{" "}
          checks it. <C>roots:</C> adds a private authority&apos;s PEM certificates, or <C>&quot;system&quot;</C> uses
          the machine&apos;s store. <C>http.get3(url, roots:)</C> takes it too, over HTTP/3.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/http-requests-take-any-method-and-headers.kav" label="tested" />
        <SrcRef file="stdlib/http/http.kav" line={193} symbol="pub fn request" label="http.request's roots" />
        <SrcRef file="stdlib/http/http.kav" line={334} symbol="pub fn get3" label="http.get3's roots" />
        <SrcRef file="tools/cli/tests/http_client.rs" line={183} symbol="http2_and_http3_trust_roots_and_large_answers_come_quickly" label="roots, tested" />
      </div>
      <H2>Limits on the answer</H2>
      <P>
        A server can be broken or hostile too. One that sends headers or a body without end would make a client read
        until its memory runs out. So every answer a client reads is held to <C>FetchLimits</C>, whose fields have
        safe defaults: <C>http.get(url)</C> is already protected.
      </P>
      <Syntax code={specBlockWith(LIMITS_FILE, "14.11.7", "pub type FetchLimits")} />
      <P>
        <C>http.request</C> and <C>http.open</C> take <C>limits:</C> for a call that needs more, or less.{" "}
        <C>http.get</C>, <C>http.post</C> and the JSON calls use the defaults:
      </P>
      <Ex name="http/fetch-limits" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An answer past a limit fails with <C>TooLarge</C>, naming the <C>FetchLimits</C> field to raise and its value.</li>
        <li>It fails as soon as that is known: a <C>content-length</C> that is too large fails before the body is read; a body without one fails once more than the limit has come.</li>
        <li>A chunked body counts as it comes, chunk sizes included.</li>
        <li>The connection is closed, so a session&apos;s next request fails.</li>
        <li>
          An HTTP/2 answer is held to both. Its headers count as HTTP/1.1 would write them, so a short header block that
          names one long entry of HTTP/2&apos;s header table many times is refused too.
        </li>
        <li>An HTTP/3 answer (<C>http.get3</C>) is held to both, each frame counted by the length it declares as soon as that has come.</li>
        <li>
          <C>http.websocket_connect</C> holds the server&apos;s answer to the default <C>max_header_bytes</C>, and each
          message it receives to the default <C>max_body_bytes</C>.
        </li>
        <li>A body, and a WebSocket&apos;s messages, are read in time in proportion to their size, however many pieces they come in: what has come is never copied again for each new piece.</li>
      </ul>
      <H2>How long a body is</H2>
      <P>
        An answer says its body&apos;s length in <C>content-length</C>, or sends it in chunks. One that says neither
        runs until the server closes the connection, as HTTP/1.1 has it. A <C>content-length</C> that isn&apos;t a
        number of bytes is <C>BadMessage</C>, never an empty body:
      </P>
      <Ex name="http/lengths" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A body cut off before its <C>content-length</C>, or before its last chunk, is <C>BadMessage</C> too.</li>
        <li>An answer to <C>HEAD</C>, a <C>204</C> and a <C>304</C> have no body, whatever their headers say.</li>
        <li><C>http.serve</C> answers a request with an unreadable <C>content-length</C> with 400.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${LIMITS_FILE}`} label="spec 14.11 · a client's limits, lengths" />
        <SrcRef file="tests/conformance/14-standard-library/http-responses-past-the-fetch-limits-fail.kav" label="limits, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http2-answers-past-the-fetch-limits-stop.kav" label="HTTP/2 limits, tested" />
        <SrcRef file={`docs/spec/${LIMITS_FILE}`} line={71} symbol="in time in proportion to their size" label="spec 14.11 · read in time to size" />
        <SrcRef file="tools/cli/tests/http_client.rs" line={183} symbol="large_answers_come_quickly" label="large answers, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-a-response-without-a-length-runs-until-close.kav" label="no length, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-an-unreadable-content-length-is-bad-message.kav" label="bad length, tested" />
      </div>
    </>
  ),
};

export const httpServeDoc: LessonDoc = {
  lead: "A server is one function from Request to Response. Route by r.method and r.path; answer with http.text or http.json_response.",
  simple: <>A server is like a shop counter: each customer brings a request, and you hand back an answer. You look at what they ask for and where, then decide what to give them.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="http/routes" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each connection runs in a task of its own, so one slow client doesn&apos;t hold up the others.</li>
        <li>The status says what happened: <C>200</C> found, <C>201</C> made, <C>404</C> not found, <C>400</C> a bad request.</li>
      </ul>
      <H2>The path and the query</H2>
      <P>
        <C>r.path</C> is the path alone, without the <C>?query</C>, so a route compares it as it is.{" "}
        <C>r.query</C> is the text after <C>?</C>, as it was sent, and <C>&quot;&quot;</C> when there is none:
      </P>
      <Ex name="http/query" />
      <P>
        The query is raw text today: reading its names and values, decoded, is an open question in the spec.
      </P>
      <SrcRef file="docs/spec/14-standard-library/11-http/README.md" line={12} label="spec 14.11 · path and query" />
      <H2>Who sent it</H2>
      <P>
        <C>r.peer</C> is the address of whoever opened the connection, for limits per client. A request made by hand
        has <C>&quot;&quot;</C>:
      </P>
      <Ex name="http/peer" />
      <P>
        Behind a proxy, <C>peer</C> is the proxy&apos;s address. Trust an address the proxy forwards in a header only
        when the request came from a proxy you list.
      </P>
      <P>
        With mutual TLS, <C>r.client_cert</C> holds the names on the client&apos;s certificate, for allowing callers by
        name, and <C>none</C> otherwise. See <Link href="/docs/networks/sockets/tls/">TLS</Link>.
      </P>
      <SrcRef file="tests/conformance/14-standard-library/http-requests-know-who-sent-them.kav" label="tested" />
      <H2>Headers</H2>
      <P>
        Headers are a list of <C>Header(name:, value:)</C>, in the order they are sent, names in lower case. A name
        may come more than once: two <C>set-cookie</C> lines stay two headers.
      </P>
      <Ex name="http/headers" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>r.header(name)</C> gives the first value of a name, or <C>none</C>. The name can be in any case.</li>
        <li><C>r.headers_named(name)</C> gives every value of a name, in order.</li>
      </ul>
      <H2>Traces</H2>
      <P>
        <C>http.serve</C> runs each handler in a span named by the request&apos;s method (<C>GET</C>), never by its
        path, which can hold ids and tokens. When the request has a W3C <C>traceparent</C> header, the span continues
        that trace, and <C>http.request</C> and the other calls send the current span&apos;s. So traces join across
        services with no code:
      </P>
      <Ex name="http/traces" />
      <P>
        A handler that knows its route names the span with it, with <C>log.name_span</C>. The route&apos;s pattern
        is one of a few names; the raw path would be a new one for every order. <C>{"\\{"}</C> keeps the brace as
        text, since <C>{"{"}</C> starts interpolation.
      </P>
      <P>
        A server the internet reaches directly sets <C>follow_trace: false</C> in its <C>ServeLimits</C>. Each
        request then starts a trace of its own, so a client can&apos;t choose trace ids or join its requests to
        someone else&apos;s trace:
      </P>
      <Ex name="http/own-trace" />
      <P>See <Link href="/docs/standard-library/logging/">Logging</Link> for spans, and for sending them to a collector.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/http-joins-traces.kav" label="joined traces, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-servers-can-start-their-own-traces.kav" label="own traces, tested" />
        <SrcRef file="tools/cli/tests/log.rs" symbol="server_spans_are_named_by_method_not_path" line={387} label="named by method, tested" />
      </div>
      <H2>Limits</H2>
      <P>
        A server faces clients that are slow, large or hostile, so <C>http.serve</C> holds each one to{" "}
        <C>ServeLimits</C>. Every field has a safe default, so <C>http.serve(listener, handler)</C> is already
        protected. Change only the ones you need:
      </P>
      <Ex name="http/limits" />
      <Syntax code={specBlockWith(LIMITS_FILE, "14.11.7", "pub type ServeLimits")} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A request that breaks a limit gets its status and the connection is closed. The handler never sees it.</li>
        <li>A client that sends its headers a byte at a time holds a task for at most <C>header_timeout</C>.</li>
        <li>A request with <C>expect: 100-continue</C> gets <C>100 Continue</C> once its size is known to fit, before it sends the body.</li>
        <li>A 503 says <C>retry-after</C>, so well-behaved clients wait before trying again.</li>
      </ul>
      <H2>Stopping</H2>
      <P>
        On Ctrl+C or <C>SIGTERM</C> (how Docker and Kubernetes stop a container), <C>http.serve</C> answers new
        connections with 503, closes those waiting for their next request, and finishes the requests under way, for
        at most <C>drain_timeout</C>. Then the program ends, without cutting a response off. A second signal ends it
        at once. See <Link href="/docs/errors/panics/when-a-program-stops/">When a program stops</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={HTTP_SPEC} label="spec 14.11 · headers, limits, stopping" />
        <SrcRef file="tests/conformance/14-standard-library/http-headers-keep-repeats.kav" label="headers, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-serve-limits-refuse-what-is-too-much.kav" label="limits, tested" />
        <SrcRef file="docs/decisions/0087-http-headers-and-server-limits.md" label="decision 0087" />
      </div>
      <H2>A client that leaves</H2>
      <P>
        While a request is answered, <C>http.serve</C> keeps reading its connection. When the client closes it, the
        handler&apos;s task is cancelled, so a request nobody waits for stops using the server. A handler that
        panics gets 500, and the server goes on.
      </P>
      <SrcRef file="tests/conformance/14-standard-library/http-handlers-stop-when-the-client-leaves.kav" label="tested" />
      <H2>HTTP/2 without TLS</H2>
      <P>
        <C>http.serve</C> answers HTTP/2 too, from a client that starts with the HTTP/2 preface without TLS, as
        services calling each other do. One connection carries many requests at once, and each runs its handler in a
        task of its own, so a slow request holds up no other:
      </P>
      <Ex name="http/h2-at-once" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>/report</C> was asked first, but <C>/ping</C> was answered first: its handler didn&apos;t wait for the slow one.</li>
        <li>On the client, each task gets its answer as soon as it comes, whatever order the requests were sent in.</li>
        <li>At most 100 requests are answered at once on a connection, and the server tells the client so. A client that opens more is cut off, its connection closed.</li>
        <li>The handler sees the same <C>Request</C> and gives the same <C>Response</C> as over HTTP/1.1.</li>
      </ul>
      <P>The same <C>ServeLimits</C> hold over HTTP/2, counted together with HTTP/1.1&apos;s, and a request past one gets the same status without running the handler:</P>
      <Ex name="http/h2-limits" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Headers past <C>max_header_bytes</C> get 431, counted as HTTP/1.1 writes them; a body past <C>max_body_bytes</C> 413; a request too slow to come 408. The connection is then closed, so each request here opens its own.</li>
        <li>Past <C>max_in_flight</C> a request gets 503 with <C>retry-after</C>, and a connection with nothing coming or being answered for <C>idle_timeout</C> is closed.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/http2-servers-answer-streams-at-once.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/http2-serve-limits-refuse-what-is-too-much.kav" label="limits, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http2-clients-past-the-streams-allowed-are-cut-off.kav" label="100 streams, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http2-idle-connections-are-closed.kav" label="idle, tested" />
      </div>
      <H2>Large bodies</H2>
      <P>
        A body up to <C>buffered_body</C> (1 MB unless you say) is read whole into <C>r.body</C>. A larger one is
        left for the handler to read as it comes, a piece at a time, with <C>r.read_body()</C>, which gives{" "}
        <C>none</C> once it has all come. An upload of any size then needs no more memory than a piece:
      </P>
      <Ex name="http/upload" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The 5-byte body fits in <C>buffered_body: 100</C>, so it is all in <C>r.body</C>, and <C>read_body</C> has nothing more.</li>
        <li>The 3000-byte body is not in <C>r.body</C>: the handler reads it with <C>read_body</C>.</li>
        <li>A read fails with a <C>NetError</C> when the client goes away during the upload.</li>
      </ul>
      <H2>Sending a file</H2>
      <P>
        <C>http.file(path)</C> answers with a file as it is read, so a file of any size is sent without being held in
        memory. Its <C>content-type</C> comes from the file&apos;s extension, and its <C>content-length</C> from its
        size:
      </P>
      <Ex name="http/file" />
      <P>
        On a plain connection (not TLS, not HTTP/2) on Linux, the system sends the file straight from the disk to the
        socket (<C>sendfile</C>), with no copy through the program. Elsewhere it is read and sent piece by piece. The{" "}
        <C>Response</C> says which file it sends in its <C>file</C> field, which is <C>none</C> for other answers:
      </P>
      <Ex name="http/file-field" />
      <H2>HEAD requests</H2>
      <P>
        <C>http.serve</C> answers a <C>HEAD</C> request itself: it runs the handler as for <C>GET</C> and sends the
        status and headers alone, never the body, the stream or the file. So one handler serves both, and a client
        learns a file&apos;s size without downloading it:
      </P>
      <Ex name="http/head" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Every answer carries at most one <C>content-length</C>: a plain body&apos;s own length, or the handler&apos;s header for a stream. A stream without one comes in chunks.</li>
        <li>A <C>HEAD</C> answer is never chunked. Over HTTP/2, its headers end the stream.</li>
        <li>A session (<C>http.open</C>) reads a <C>HEAD</C> answer&apos;s head alone, whatever length it names, then the next answer.</li>
      </ul>
      <SrcRef file="tests/conformance/14-standard-library/http-head-sends-headers-only.kav" label="tested" />
      <P>
        To send something else as it is read, give a <C>Response</C> a reader from <C>fs.chunks</C> as its{" "}
        <C>stream</C>: <C>Response(status: 200, headers: [], body: Bytes([]), stream: reader)</C>.
      </P>
      <H2>Forms with files</H2>
      <P>
        An HTML form with files sends a <C>multipart/form-data</C> body. <C>http.form(r)</C> reads it a part at a
        time, and each part&apos;s data as it comes, so a large upload is never all in memory:
      </P>
      <Syntax code={specBlockWith(`${HTTP_DIR}/03-forms-and-urls.md`, "14.11.3", "const form = try http.form(r)")} />
      <Table header={formTable().header} rows={formTable().rows} />
      <P>A form that isn&apos;t <C>multipart/form-data</C>, has no boundary, or is cut off fails with <C>BadMessage</C>.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={HTTP_SPEC} label="spec 14.11 · large bodies, forms" />
        <SrcRef file="tests/conformance/14-standard-library/http-large-bodies-stream.kav" label="bodies, tested" />
        <SrcRef file="tests/conformance/14-standard-library/http-forms-read-part-by-part.kav" label="forms, tested" />
        <SrcRef file="docs/decisions/0089-streamed-http-bodies.md" label="decision 0089" />
        <SrcRef file="docs/decisions/0090-forms-read-part-by-part.md" label="decision 0090" />
      </div>
    </>
  ),
};

export const httpJsonDoc: LessonDoc = {
  lead: "post_json and get_json send and read your own types; read_json and json_response do it on the server. The type is the contract.",
  simple: <>The client and the server fill in the same form: your own type. Anything sent that doesn&apos;t fit the form is refused, on both sides, so neither side works with data it can&apos;t use.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="http/sub-json" />
      <P>
        The client and the server share <C>Order</C>. A body that isn&apos;t an <C>Order</C> is refused with status
        400 on the server, and with <C>BadJson</C> on the client. A status that isn&apos;t a success fails with{" "}
        <C>Status(code)</C>:
      </P>
      <Ex name="http/sub-status" />
    </>
  ),
};

/** Spec 14.11's rows for an HTTP/2 client that takes many requests. */
const h2Table = () => {
  const t = specTables(`${HTTP_DIR}/04-http2.md`, "14.11.4").find((x) => x.header[0] === "Function" && x.rows.some((r) => r[0].includes("h2.connect(")));
  if (!t) throw new Error("spec 14.11: no table of h2.connect");
  return { header: t.header, rows: t.rows.filter((r) => /^`(h2\.connect|c\.)/.test(r[0])) };
};

export const httpSessionDoc: LessonDoc = {
  lead: "http.open keeps one connection open for many requests, instead of connecting again for each.",
  simple: <>Like staying on one phone call to ask several questions, instead of hanging up and dialling again for each one. Each question waits for its answer before the next.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="http/session" />
      <P>
        Requests on a session go one after another, each waiting for its answer. A session is for one task at a time:
        give each task its own, so no task reads another&apos;s answer.
      </P>
      <H2>What the machine does</H2>
      <P>
        One HTTPS request through a session, step by step: from the name looked up, through the handshakes, to the
        reply read in pieces. It reaches a real server, so it is shown, not run; the compiler checked it:
      </P>
      <Explainer id="https-get" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/http/http.kav" line={408} symbol="open" />
        <SrcRef file="stdlib/http/http.kav" line={324} label="http.kav:324 · the request as text" />
        <SrcRef file="runtime/net/src/net/connect.rs" line={49} label="connect.rs:49 · lookup and connect" />
        <SrcRef file="runtime/net/src/net/tls.rs" line={84} label="tls.rs:84 · rustls, Mozilla's roots" />
        <SrcRef file="runtime/net/src/net/poller.rs" line={5} label="poller.rs · the readiness queue" />
      </div>
      <H2>One HTTP/2 connection for many tasks</H2>
      <P>
        A service that speaks HTTP/2 itself, as gRPC does, connects once with <C>h2.connect</C> from{" "}
        <C>std.http.h2</C>. Several tasks can share the <C>H2Client</C> it gives: each request is on a stream of its
        own, all open at once, and each answer goes to the task that asked, in whatever order the server sends them.
      </P>
      <Ex name="http/h2-client" />
      <Table header={h2Table().header} rows={h2Table().rows} wrapFirst />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A pool replaces a client whose <C>going_away()</C> is true: the server sent GOAWAY, or the connection broke.</li>
        <li>After <C>close()</C>, a request fails with <C>Protocol</C>.</li>
        <li>A stream the server resets fails only its own request.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/http2-connections-take-many-requests.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/http2-requests-are-open-at-once.kav" label="open at once, tested" />
      </div>
    </>
  ),
};

/** Spec 14.11's table of WebSockets and event streams. */
const socketTable = () => {
  const t = specTables(`${HTTP_DIR}/06-websockets.md`, "14.11.6").find((x) => x.header[0] === "Written" && x.rows.some((r) => r[0].includes("http.websocket(")));
  if (!t) throw new Error("spec 14.11: no table of http.websocket");
  return t;
};

export const httpSocketsDoc: LessonDoc = {
  lead: "A handler can answer with a connection that stays open: a WebSocket, for messages both ways, or an event stream, for news the server sends.",
  simple: <>A normal request is like a letter and its reply. A WebSocket is like a phone call: once it is open, both sides talk whenever they like. An event stream is like a radio: the server keeps sending, and the browser listens.</>,
  minutes: 4,
  before: ["networks/http/serving"],
  body: (
    <>
      <P>
        <C>http.websocket(r, session)</C> accepts a WebSocket, then hands the connection to <C>session</C>, on the
        connection&apos;s own task, until it returns. This one answers every message:
      </P>
      <Ex name="http/websocket" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>ws.receive()</C> gives the next message, <C>WsMessage.Text</C> or <C>WsMessage.Binary</C>, or <C>none</C> once the other end closed, so <C>?? break</C> ends the loop.</li>
        <li>A request that isn&apos;t a WebSocket gets 400.</li>
        <li>Pings are answered without the program seeing them.</li>
        <li>One task may <C>receive</C> while other tasks send on the same WebSocket. Sends take turns, in the order they asked, and each writes its whole message, so two messages never mix on the wire. Receiving is for one task at a time.</li>
      </ul>
      <H2>Events</H2>
      <P>
        <C>http.events(r, feed)</C> answers with server-sent events, which a browser reads with{" "}
        <C>EventSource</C>. Each line of the data becomes a <C>data:</C> line:
      </P>
      <Ex name="http/events" />
      <H2>Every function</H2>
      <Table header={socketTable().header} rows={socketTable().rows} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A message larger than <C>max_body_bytes</C> closes the socket with status 1009.</li>
        <li>A WebSocket or an event stream counts as a connection, not as a request in flight.</li>
        <li>Over HTTP/2 and HTTP/3 neither is offered yet: such a request gets 501.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${HTTP_DIR}/06-websockets.md`} label="spec 14.11 · WebSockets and events" />
        <SrcRef file="tests/conformance/14-standard-library/http-websockets-and-events.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/websocket-sends-from-many-tasks-stay-whole.kav" label="sends from many tasks, tested" />
        <SrcRef file="docs/decisions/0092-websockets-and-server-sent-events.md" label="decision 0092" />
      </div>
    </>
  ),
};
