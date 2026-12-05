import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, Syntax } from "./parts";

// ---------- HTTP › Safe URLs and headers, Serving HTTP/3 ----------
//
// Spec 14.11: text from outside can never add a line to a request or a
// response (URLs, methods, headers, a handler's response, a malformed
// request); and http.serve answering HTTP/3 beside HTTP/1.1 and HTTP/2.

const SPEC = "docs/spec/14-standard-library/11-http.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const httpSafeDoc: LessonDoc = {
  lead: "A URL, a method or a header often comes from outside the program. In std.http none of them can add a line to a request or a response, so header injection and response splitting can't happen.",
  simple: <>HTTP messages are lines of text. If a user could slip a line break into one, they could add a line of their own, such as a cookie that makes them an admin. Kavach checks every place such text goes, on both sides, and refuses the message instead.</>,
  minutes: 5,
  before: ["networks/http/calling-an-api", "networks/http/serving"],
  body: (
    <>
      <H2>What a URL may hold</H2>
      <P>
        The client takes only a plain URL: <C>http://</C> or <C>https://</C>, a host, an optional port from 1 to 65535,
        then the path. Anything else gives <C>BadUrl</C> before anything is sent:
      </P>
      <Ex name="http/bad-url" />
      <ul className={list}>
        <li>The host is a name of ASCII letters, digits, <C>-</C>, <C>.</C> and <C>_</C>, at most 253 characters, or an IPv6 address in brackets: <C>http://[::1]:8080/</C>. A name past ASCII is written in its <C>xn--</C> form.</li>
        <li>A user and password before the host are refused: send them in an <C>authorization</C> header.</li>
        <li>A control character (a CR, LF, tab or NUL) anywhere in the URL is refused, and so is an empty or unreadable port.</li>
        <li><C>http.websocket_connect</C> takes <C>ws://</C> and <C>wss://</C> URLs by the same rules, and a session&apos;s <C>s.get(path)</C> takes its path by the rules of a path.</li>
      </ul>
      <P>The path and its <C>?query</C> are sent as written, with a space and characters past ASCII percent-encoded. The <C>#fragment</C> is not sent:</P>
      <Ex name="http/path-encoded" />
      <H2>Putting text into a URL</H2>
      <P>
        Text put into a URL, such as a search word or a name with a <C>/</C> or a <C>&amp;</C>, is encoded first with{" "}
        <C>http.percent_encode(text)</C>. Every byte of its UTF-8 but the unreserved characters (ASCII letters,
        digits, <C>-</C>, <C>.</C>, <C>_</C>, <C>~</C>) becomes <C>%XX</C>, in capitals, so <C>&amp;</C>,{" "}
        <C>=</C>, <C>/</C>, <C>?</C>, <C>+</C>, <C>%</C> and a space can&apos;t change what the URL means.{" "}
        <C>http.percent_decode(text)</C> turns each <C>%XX</C> back:
      </P>
      <Ex name="http/percent" />
      <ul className={list}>
        <li>Decoding takes <C>%xx</C> in capitals or not. A <C>+</C> stays a <C>+</C>: a form&apos;s <C>+</C> for a space is the form&apos;s own rule.</li>
        <li>A <C>%</C> without two hexadecimal digits after it, or bytes that aren&apos;t UTF-8, fail with <C>BadUrl</C>.</li>
        <li>Both are written in Kavach, in <C>std.http</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/http/http.kav" line={272} symbol="pub fn percent_encode" />
        <SrcRef file="stdlib/http/http.kav" line={294} symbol="pub fn percent_decode" />
        <SrcRef file={`${TESTS}/http-percent-encode-keeps-only-unreserved-characters.kav`} label="encode, tested" />
        <SrcRef file={`${TESTS}/http-percent-decode-refuses-a-bad-escape.kav`} label="a bad escape, tested" />
      </div>
      <H2>What a request may hold</H2>
      <P>
        A method must be an HTTP token: one or more ASCII letters, digits and{" "}
        <C>{"!#$%&'*+-.^_`|~"}</C>. So must a header&apos;s name. A header&apos;s value must not hold a CR, LF or NUL. Anything
        else fails with <C>BadMessage</C> before anything is sent:
      </P>
      <Ex name="http/bad-header" />
      <ul className={list}>
        <li>A tab and characters past ASCII in a value are fine.</li>
        <li>This holds in <C>http.request</C> and a session&apos;s <C>s.request</C>, over HTTP/1.1 and HTTP/2 alike. The other calls choose their method and headers themselves.</li>
      </ul>
      <H2>What a response may hold</H2>
      <P>
        <C>http.serve</C> holds a handler&apos;s response to the same rule, so text a handler copies into a header, such
        as a redirect&apos;s <C>location</C>, can&apos;t add a line to its answer. Such a response is not sent: the client
        gets 500 in its place, and the server logs why at <Link href="/docs/standard-library/logging/">error</Link>:
      </P>
      <Ex name="http/bad-response" />
      <ul className={list}>
        <li>It is the same over HTTP/1.1 and HTTP/2, as for a handler that panics.</li>
        <li>The server sends header names in lower case, whatever case the handler wrote. So a <C>Content-Length</C> from a handler is its <C>content-length</C>, and the answer carries one length at most.</li>
      </ul>
      <H2>What a request to a server may hold</H2>
      <P>
        Over HTTP/1.1 a CR and LF together end a header line. A line with whitespace before its colon or at its start,
        or with a lone CR or LF or a NUL in its value, is malformed. <C>http.serve</C> answers it with 400, and the
        handler never runs:
      </P>
      <Ex name="http/bad-request-400" />
      <P>
        Over HTTP/2 and HTTP/3, a header whose name isn&apos;t a token in lower case, or whose value holds a CR, LF or
        NUL, is malformed too, and gets 400 the same way.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={221} label="spec 14.11 · what a URL may hold" />
        <SrcRef file={SPEC} line={230} label="what a request may hold" />
        <SrcRef file={SPEC} line={240} label="what a response may hold" />
        <SrcRef file={SPEC} line={244} label="what a request to a server may hold" />
        <SrcRef file="stdlib/http/client.kav" label="the client's checks" />
        <SrcRef file="stdlib/http/message.kav" label="tokens and values" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/http-urls-never-add-a-line-to-a-request.kav`} label="URLs, tested" />
        <SrcRef file={`${TESTS}/http-urls-send-their-path-percent-encoded.kav`} label="paths, tested" />
        <SrcRef file={`${TESTS}/http-methods-and-headers-never-add-a-line-to-a-request.kav`} label="requests, tested" />
        <SrcRef file={`${TESTS}/http-responses-never-add-a-line.kav`} label="responses, tested" />
        <SrcRef file={`${TESTS}/http-responses-carry-one-content-length.kav`} label="one length, tested" />
        <SrcRef file={`${TESTS}/http-malformed-request-headers-get-400.kav`} label="HTTP/1.1 400, tested" />
        <SrcRef file={`${TESTS}/http2-malformed-request-headers-get-400.kav`} label="HTTP/2 400, tested" />
        <SrcRef file="tests/integration/fuzz-urls.kav" label="URLs fuzzed" />
      </div>
    </>
  ),
};

export const httpServe3Doc: LessonDoc = {
  lead: "With http3: true, http.serve answers HTTP/3 over QUIC as well, with the same handler, on the same port number.",
  simple: <>HTTP/3 is a newer road to the same shop. It is quicker on a weak mobile network, as one lost packet doesn&apos;t hold up everything behind it. The shop and its counter stay the same: your handler answers whichever road the customer came by.</>,
  minutes: 4,
  before: ["networks/http/serving", "networks/sockets/quic"],
  body: (
    <>
      <Syntax
        code={
          'use std.fs\nuse std.http\nuse std.net\n\nfn hello(r: Request) -> Response {\n    http.text(200, `hello from {r.path}`)\n}\n\nfn main() ! Error {\n    const cert = try fs.read_text("server.pem")\n    const key = try fs.read_text("server.key")\n    const listener = try net.listen_tls("0.0.0.0:8443", cert, key, protocols: ["h2", "http/1.1"])\n    try http.serve(listener, hello, cert: cert, key: key, http3: true)\n}'
        }
      />
      <ul className={list}>
        <li>HTTP/1.1 and HTTP/2 come on <C>listener</C>, over TCP. HTTP/3 comes over <Link href="/docs/networks/sockets/quic/">QUIC</Link>, on UDP at the same address and port number, offering <C>h3</C>.</li>
        <li>The handler sees the same <C>Request</C> and gives the same <C>Response</C> on all three.</li>
        <li>QUIC always runs over TLS 1.3, so <C>cert</C> and <C>key</C> (PEM text, as <C>net.listen_tls</C> takes them) prove who the server is. <C>key</C> takes a secret.</li>
        <li>Browsers move to HTTP/3 only from <C>https://</C>, so the TCP side is usually <C>net.listen_tls</C> with the same certificate.</li>
        <li>Every answer sent over TCP then says where HTTP/3 is, with <C>alt-svc: h3=&quot;:8443&quot;</C>, the listener&apos;s port. Browsers and other clients move to HTTP/3 for the next requests.</li>
      </ul>
      <P>Without <C>cert</C> and <C>key</C>, <C>http.serve</C> fails at once, before anything is served:</P>
      <Ex name="http/h3-needs-cert" />
      <H2>The same rules as over TCP</H2>
      <ul className={list}>
        <li>Each request stream&apos;s handler runs in a task of its own, as over HTTP/2. A client may have 100 streams open at once on a connection.</li>
        <li>The same <Link href="/docs/networks/http/serving/#limits">ServeLimits</Link> hold, counted together with the TCP side&apos;s connections and requests in flight. Headers past <C>max_header_bytes</C> get 431, a body past <C>max_body_bytes</C> 413, a request too slow 408, broken frames 400.</li>
        <li>Past <C>max_in_flight</C> a request gets 503 with <C>retry-after</C>, and past <C>max_connections</C> a new connection is closed. A connection with no request open for <C>idle_timeout</C> is closed.</li>
        <li>A handler that panics gets 500. A <C>HEAD</C> answer is its headers alone, and a streamed response is sent as it is read.</li>
        <li><C>r.peer</C> is the client&apos;s address. On a stop signal, new HTTP/3 connections are closed at once, and those open finish their requests within the same <C>drain_timeout</C>.</li>
      </ul>
      <Note>
        Not part of this version, over HTTP/3: a body read piece by piece (the body is read whole into <C>r.body</C>, and{" "}
        <C>r.read_body()</C> gives <C>none</C>), a handler cancelled when its client leaves, WebSockets and server-sent
        events (501), client certificates (<C>r.client_cert</C> is <C>none</C>), and telling clients to go on a stop.{" "}
        <C>http.get</C> doesn&apos;t move to HTTP/3 on its own when a server announces it: call <C>http.get3</C>.
      </Note>
      <Note>
        A TLS example needs certificates, which expire, so the server above isn&apos;t run on this page. The test below
        makes a fresh certificate authority and serves one handler over HTTP/1.1, HTTP/2 and HTTP/3 every time
        Kavach&apos;s tests run.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} line={345} label="spec 14.11 · serving HTTP/3" />
        <SrcRef file="docs/decisions/0022-http2-and-http3.md" label="decision 0022" />
        <SrcRef file="stdlib/http/h3serving.kav" label="std.http's HTTP/3 server" />
        <SrcRef file="tools/cli/tests/tls.rs" line={326} symbol="one_handler_answers_http3_beside_tcp" label="tested" />
        <SrcRef file={`${TESTS}/http3-serving-needs-a-cert-and-key.kav`} label="a certificate needed, tested" />
      </div>
    </>
  ),
};
