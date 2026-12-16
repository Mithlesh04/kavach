import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- HTTP › Compression and caching, Cookies, Serving files, CORS ----------
//
// Spec 14.11.8 (decision 0246): what a handler calls to answer as browsers
// and caches expect. http.serve changes nothing by itself.

const FILE = "14-standard-library/11-http/08-serving.md";
const SPEC = `docs/spec/${FILE}`;
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const httpCompressionDoc: LessonDoc = {
  lead: "http.compressed packs an answer in the format the browser reads, and http.not_modified answers 304 when the browser already has the page.",
  simple: <>Sending less is faster. One way is to squeeze the page before posting it. The other is to say &quot;nothing changed since your last visit&quot; and send no page at all.</>,
  minutes: 4,
  before: ["networks/http/serving"],
  body: (
    <>
      <H2>Compressing an answer</H2>
      <P>
        A request says which formats it reads in <C>accept-encoding</C>. <C>http.compressed(r, response)</C> picks one
        and packs the body:
      </P>
      <Ex name="http/compressed" />
      <ul className={list}>
        <li>It picks the format the client likes most, and <C>br</C>, then <C>zstd</C>, then <C>gzip</C> when it likes them the same.</li>
        <li>A body under 1,024 bytes is sent as it is, and so are pictures, video and archives, which are packed already. Only text, JSON, XML, JavaScript and <C>application/wasm</C> are compressed.</li>
        <li>So is an answer whose <C>cache-control</C> says <C>no-transform</C>.</li>
        <li>The answer says <C>vary: accept-encoding</C>, so a cache keeps the packed and plain answers apart.</li>
      </ul>
      <P><C>http.serve</C> compresses nothing unless a handler asks.</P>
      <H2>A file or a stream</H2>
      <P>
        An answer sent in pieces, such as a file from <C>http.file</C>, is compressed as it is sent. So a file of any
        size is never held whole in memory:
      </P>
      <Ex name="http/compressed-stream" />
      <ul className={list}>
        <li>This is always <C>gzip</C>. When the client doesn&apos;t take <C>gzip</C>, the answer goes as it is.</li>
        <li>Each piece goes out as soon as it is made, and the client can read all of it at once.</li>
        <li>The packed length isn&apos;t known ahead, so the answer comes in chunks, with no <C>content-length</C>.</li>
      </ul>
      <P>
        To compress files once, when you build the site, see{" "}
        <Link href="/docs/networks/http/serving-files/#files-compressed-ahead">Files compressed ahead</Link>.
      </P>
      <H2>A compressed upload</H2>
      <P>
        <C>http.decoded_body(r, most:)</C> gives a request&apos;s body unpacked, and stops at <C>most</C> bytes. So a
        small upload that would unpack to gigabytes can&apos;t fill the server&apos;s memory:
      </P>
      <Ex name="http/decoded-body" />
      <H2>Not sending it again</H2>
      <P>
        An <C>etag</C> names one version of a page. The browser keeps the page and sends the name back in{" "}
        <C>if-none-match</C>. When it is still the same, <C>http.not_modified</C> answers <C>304</C> with no body:
      </P>
      <Ex name="http/not-modified" />
      <ul className={list}>
        <li>A <C>last-modified</C> header works the same way, with <C>if-modified-since</C>. <C>http.date(ms)</C> writes a moment as HTTP does.</li>
        <li>Only <C>GET</C> and <C>HEAD</C> requests, and answers of 200, become a 304. Anything else is given back as it is.</li>
      </ul>
      <P><C>http.cache_control</C> writes how long the answer stays fresh. With no field set it says <C>no-cache</C>: keep it, but ask each time.</P>
      <SpecCode file={FILE} number="14.11.8" text="pub type CacheControl" />
      <H2>Not undoing someone&apos;s change</H2>
      <P>
        Two people open the same order, and both save it. The second save would undo the first. So the client sends
        back the <C>etag</C> it read, in <C>if-match</C>, and <C>http.changed</C> refuses a save made for an older
        version with <C>412</C>:
      </P>
      <Ex name="http/changed" />
      <ul className={list}>
        <li>It gives <C>none</C> when the handler may go on. Call it before you change anything.</li>
        <li><C>if-none-match: *</C> on a <C>PUT</C> means &quot;only if there is none yet&quot;. Give <C>none</C> as the tag when there is none.</li>
        <li>With <C>modified_ms:</C> it also checks <C>if-unmodified-since</C>, when the request has no <C>if-match</C>.</li>
        <li>A request with none of these headers goes on. To insist on one, answer <C>428</C> when <C>{'r.header("if-match")'}</C> is <C>none</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.8 · compression, caching" />
        <SrcRef file="docs/decisions/0246-http-serving-helpers.md" label="decision 0246" />
        <SrcRef file="stdlib/http/compressing.kav" symbol="pub fn compressed" />
        <SrcRef file="stdlib/http/caching.kav" symbol="pub fn not_modified" />
        <SrcRef file="docs/decisions/0302-compressing-piece-by-piece.md" label="decision 0302" />
        <SrcRef file={`${TESTS}/http-compressed-streams-go-piece-by-piece.kav`} label="streams, tested" />
        <SrcRef file={`${TESTS}/http-changed-refuses-a-write-for-another-version.kav`} label="412, tested" />
        <SrcRef file={`${TESTS}/http-compressed-answers-in-the-format-the-client-accepts.kav`} label="formats, tested" />
        <SrcRef file={`${TESTS}/http-compressed-leaves-what-cant-gain.kav`} label="left as it is, tested" />
        <SrcRef file={`${TESTS}/http-decoded-body-reads-compressed-uploads.kav`} label="uploads, tested" />
        <SrcRef file={`${TESTS}/http-not-modified-answers-304.kav`} label="304, tested" />
        <SrcRef file={`${TESTS}/http-cache-control-writes-its-fields-in-order.kav`} label="cache-control, tested" />
      </div>
    </>
  ),
};

export const httpCookiesDoc: LessonDoc = {
  lead: "http.cookies reads the cookies a browser sent, and http.set_cookie writes one with safe settings.",
  simple: <>A cookie is a small note the server hands to the browser. The browser shows the note on every later visit, so the server knows who came back.</>,
  minutes: 3,
  before: ["networks/http/serving"],
  body: (
    <>
      <Ex name="http/cookies" />
      <P>The settings you don&apos;t give are the safe ones:</P>
      <Table
        header={["Field", "Default", "Means"]}
        rows={[
          ["`secure`", "`true`", "sent over `https://` only"],
          ["`http_only`", "`true`", "scripts in the page can't read it"],
          ["`same_site`", "`\"Lax\"`", "mostly not sent with other sites' requests; `\"Strict\"` and `\"None\"` are the others"],
          ["`path`", "`\"/\"`", "sent for every path of the site"],
          ["`domain`", "`\"\"`", "only the host that set it"],
          ["`max_age`", "`none`", "kept until the browser closes; a number is seconds, and 0 deletes the cookie"],
          ["`partitioned`", "`false`", "`true` keeps one copy for each site the page is shown in"],
        ]}
      />
      <H2>What a cookie may hold</H2>
      <P>
        A value can&apos;t hold a space, a quote, a comma, a semicolon, a backslash or anything past ASCII. Encode such
        text with <C>http.percent_encode</C> first. A cookie that browsers would refuse fails here instead:
      </P>
      <Ex name="http/bad-cookies" />
      <ul className={list}>
        <li>When a name comes twice, <C>http.cookies</C> keeps the first value.</li>
        <li>A cookie is text anyone can change. Put a random id in it, such as <Link href="/docs/standard-library/cryptography/">crypto.token()</Link>, or sign it.</li>
      </ul>
      <H2>A cookie nobody can change</H2>
      <P>
        <C>http.sign_cookie</C> adds a signature made with your key. <C>http.signed_cookie</C> gives the value back
        only when that key signed it for that name, and <C>none</C> otherwise:
      </P>
      <Ex name="http/signed-cookie" />
      <ul className={list}>
        <li>The key is secret text of at least 32 bytes; a shorter one panics. Make one with <C>crypto.token()</C>, keep it, and read it with <C>env</C>, so the cookies still work after a restart.</li>
        <li>The browser can still read a signed value, so keep secrets out of it.</li>
        <li>A signed cookie can be sent again after its <C>max_age</C>. A value that must end says when in itself.</li>
        <li>To change keys, sign with the new one and read with both: <C>{'http.signed_cookie(r, "user", new) ?? http.signed_cookie(r, "user", old)'}</C>.</li>
      </ul>
      <P>
        This page is the server&apos;s side. A program that calls servers keeps their cookies in a{" "}
        <Link href="/docs/networks/http/kept-cookies/">jar</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.8 · cookies" />
        <SrcRef file="stdlib/http/cookies.kav" symbol="pub fn cookies" />
        <SrcRef file="stdlib/http/cookies.kav" symbol="pub fn set_cookie" />
        <SrcRef file="stdlib/http/cookies.kav" symbol="pub fn sign_cookie" />
        <SrcRef file={`${TESTS}/http-signed-cookies-tell-a-changed-one.kav`} label="signed, tested" />
        <SrcRef file={`${TESTS}/http-cookie-keys-are-32-bytes.kav`} label="short keys, tested" />
        <SrcRef file={`${TESTS}/http-cookies-reads-every-cookie-header.kav`} label="reading, tested" />
        <SrcRef file={`${TESTS}/http-set-cookie-defaults-are-safe.kav`} label="defaults, tested" />
      </div>
    </>
  ),
};

export const httpFilesDoc: LessonDoc = {
  lead: "http.from_dir serves a folder of files and can't be led outside it. http.send_file serves one file, whole or in part.",
  simple: <>A web site is often just a folder of files. Point the server at the folder, and it hands out what is inside, and nothing else on the disk.</>,
  minutes: 4,
  before: ["networks/http/serving"],
  body: (
    <>
      <H2>A folder</H2>
      <P>
        <C>http.from_dir(r, root, strip:)</C> takes <C>strip</C> off the path&apos;s start, then sends the file under{" "}
        <C>root</C> that the rest names:
      </P>
      <Ex name="http/from-dir" />
      <ul className={list}>
        <li>A part of the path that starts with <C>.</C> gets 404: <C>..</C>, and hidden files such as <C>.env</C>. So does one that holds a <C>\</C>, a <C>:</C> or a control character.</li>
        <li>A link inside the folder is never followed, so it can&apos;t lead out either.</li>
        <li>A folder sends its <C>index.html</C>. Without the final <C>/</C> the browser is sent to the path with one, so the page&apos;s own links work.</li>
        <li>There is no list of a folder&apos;s files.</li>
      </ul>
      <H2>One file</H2>
      <P>
        <C>http.send_file(r, path)</C> sends a file with an <C>etag</C> and <C>last-modified</C>, so it answers{" "}
        <Link href="/docs/networks/http/compression-and-caching/#not-sending-it-again">304</Link> on its own. It also
        answers a range, which is how a browser jumps to the middle of a video:
      </P>
      <Ex name="http/send-file" />
      <ul className={list}>
        <li><C>206</C> is a part of the file, and <C>content-range</C> says which part. <C>416</C> means the range starts past the end.</li>
        <li>Only the bytes asked for are read, so a part of a large video costs no more than its size.</li>
        <li><C>from_dir</C> sends its files the same way. <C>http.file(path)</C> sends one with neither.</li>
        <li>A request made for <Link href="/docs/networks/http/compression-and-caching/#not-undoing-someone-s-change">another version</Link> of the file gets 412.</li>
      </ul>
      <P>A request may ask for several parts at once, as a PDF reader does. They come in one answer, in the order asked:</P>
      <Ex name="http/ranges-many" />
      <P>
        A client may ask for at most 16 parts, and for no more bytes in all than the file has. Past either, it gets the
        whole file.
      </P>
      <H2>Files compressed ahead</H2>
      <P>
        Compressing a file once, when you build the site, is cheaper than compressing it for each answer. With{" "}
        <C>precompressed: true</C>, <C>from_dir</C> and <C>send_file</C> look beside <C>app.js</C> for{" "}
        <C>app.js.br</C>, <C>app.js.zst</C> or <C>app.js.gz</C>, and send the one the browser likes most:
      </P>
      <Ex name="http/precompressed" />
      <ul className={list}>
        <li>The answer keeps the file&apos;s own <C>content-type</C>, and says <C>vary: accept-encoding</C>.</li>
        <li>A packed file older than the file itself is left out: it was made from the old one. So is a link or a folder.</li>
        <li>There is no <C>app.js.gz</C> here, so a browser that takes only <C>gzip</C> gets the file as it is.</li>
        <li>It is off unless you ask.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.8 · files, a folder of files" />
        <SrcRef file="stdlib/http/files.kav" symbol="pub fn send_file" />
        <SrcRef file="stdlib/http/files.kav" symbol="pub fn from_dir" />
        <SrcRef file={`${TESTS}/http-from-dir-never-leaves-its-folder.kav`} label="never outside, tested" />
        <SrcRef file={`${TESTS}/http-send-file-answers-ranges.kav`} label="ranges, tested" />
        <SrcRef file={`${TESTS}/http-send-file-answers-several-ranges.kav`} label="several ranges, tested" />
        <SrcRef file={`${TESTS}/http-precompressed-files-go-in-place.kav`} label="compressed ahead, tested" />
      </div>
    </>
  ),
};

export const httpCorsDoc: LessonDoc = {
  lead: "A Cors value lists which sites' pages may call your server. http.preflight answers the browser's question, and http.with_cors lets the page read the answer.",
  simple: <>A browser won&apos;t let a page from one site read another site&apos;s answers unless that site says yes. CORS is how your server says yes, and to whom.</>,
  minutes: 3,
  before: ["networks/http/serving"],
  body: (
    <>
      <Ex name="http/cors" />
      <ol className="m-0 flex list-decimal flex-col gap-1.5 pl-5">
        <li>Before some requests the browser asks first, with an <C>OPTIONS</C> request: the preflight. <C>http.preflight</C> answers it, and gives <C>none</C> for every other request.</li>
        <li>The handler answers the real request, and <C>http.with_cors</C> adds the headers that let the page read it.</li>
        <li>For a site that isn&apos;t listed, both allow nothing, and the browser keeps the answer from the page.</li>
      </ol>
      <Note>
        The second site still got a 200: the browser, not the server, stops the page. CORS protects your users&apos;
        browsers. It doesn&apos;t replace checking who is calling.
      </Note>
      <SpecCode file={FILE} number="14.11.8" text="pub type Cors" />
      <ul className={list}>
        <li>Both answers say <C>vary: origin</C>, so a cache keeps one site&apos;s answer from another.</li>
      </ul>
      <H2>How to write an origin</H2>
      <P>
        An origin is compared letter by letter, so write it as browsers send it: the scheme and the host in lower case,
        a port only when it isn&apos;t the scheme&apos;s own, no path and no <C>/</C> at the end.{" "}
        <C>http://localhost:3000</C> and <C>http://localhost:8080</C> are two origins. There are no patterns, such as{" "}
        <C>https://*.example.com</C>. An origin no browser sends would never match, so it is refused like the mistakes below.
      </P>
      <H2>Credentials</H2>
      <P>
        Credentials are what the browser adds to a request by itself: cookies, TLS client certificates and its own
        logins. <C>credentials: true</C> lets them come along. Two origins can&apos;t go with it:
      </P>
      <ModuleTable file={FILE} number="14.11.8" first="`origins`" />
      <P>
        A <C>Cors</C> that breaks one of these rules is a compile error when its values are known. When they are worked
        out while the program runs, it panics where the <C>Cors</C> is made, not at the first request. Here the first two are fine:
      </P>
      <Ex name="http/cors-credentials.fails" />
      <P>When a page with no address of its own must act for a user:</P>
      <ul className={list}>
        <li>Send a token. An <C>authorization</C> header that the page&apos;s code sets is not a credential here: list it with <C>{'headers: ["authorization"]'}</C>, and leave <C>credentials</C> out. Another website doesn&apos;t have the token.</li>
        <li>Or give the page an address, from a small local server such as <C>http://localhost:3000</C>, and list that.</li>
        <li>A program that knows the risk and takes it can write the <C>access-control-…</C> headers on its <C>Response</C> itself.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.8 · CORS" />
        <SrcRef file="stdlib/http/cors.kav" symbol="pub fn preflight" />
        <SrcRef file="stdlib/http/cors.kav" symbol="pub fn with_cors" />
        <SrcRef file={`${TESTS}/http-cors-preflight-allows-what-is-listed.kav`} label="preflight, tested" />
        <SrcRef file={`${TESTS}/http-with-cors-lets-listed-origins-read.kav`} label="reading, tested" />
        <SrcRef file={`${TESTS}/http-cors-compares-origins-exactly.kav`} label="origins compared, tested" />
        <SrcRef file={`${TESTS}/http-cors-known-credentials-for-anyone-are-refused.kav`} label="refused by the compiler, tested" />
        <SrcRef file={`${TESTS}/http-cors-refuses-credentials-for-anyone.kav`} label="refused while running, tested" />
      </div>
    </>
  ),
};
