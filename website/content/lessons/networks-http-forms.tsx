import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, P, SpecCode } from "./parts";
import { Table } from "./spec-table";

// ---------- HTTP › Forms, URLs in parts ----------
//
// Spec 14.11.3: forms read and sent (decisions 0090), and a URL or a
// query split into its parts and put together again.

const FILE = "14-standard-library/11-http/03-forms-and-urls.md";
const SPEC = `docs/spec/${FILE}`;
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

/** The spec's table with a row that holds `text`. */
const tableWith = (text: string) => {
  const t = specTables(FILE, "14.11.3").find((x) => x.rows.some((r) => r[0].includes(text)));
  if (!t) throw new Error(`spec 14.11.3: no table of ${text}`);
  return t;
};
const form = tableWith("form.next()");
const query = tableWith("http.parse_query");

export const httpFormsDoc: LessonDoc = {
  lead: "http.form_fields reads a plain form and http.form reads one with files, a piece at a time. http.post_form and http.post_multipart send them.",
  simple: <>When you fill in a form on a web page, the browser sends your answers in a fixed layout. Kavach reads that layout for you. A photo in the form comes in small pieces, so even a huge one doesn&apos;t fill the memory.</>,
  minutes: 4,
  before: ["networks/http/serving"],
  body: (
    <>
      <H2>A plain form</H2>
      <P>
        <C>http.post_form(url, fields)</C> sends what a page&apos;s simple form sends, and{" "}
        <C>http.form_fields(r)</C> reads it on the server, as a list of <C>Param(name:, value:)</C>:
      </P>
      <Ex name="http/form-plain" />
      <ul className={list}>
        <li><C>&amp;</C>, spaces and other characters in a value are encoded and decoded for you.</li>
        <li>A body of another type, one that isn&apos;t UTF-8, or one with a broken <C>%</C> fails with <C>BadMessage</C>.</li>
        <li>A large body is read too, whether or not it was kept whole in <C>r.body</C>.</li>
      </ul>
      <H2>A form with files</H2>
      <P>
        A form with files is sent as <C>multipart/form-data</C>. <C>http.form(r)</C> reads it a part at a time, and
        each part&apos;s data as it comes:
      </P>
      <Ex name="http/form-files" />
      <ul className={list}>
        <li>A <C>FormField</C> with a <C>filename</C> is a file; without one, a plain field.</li>
        <li>Its data is <C>value</C>, then each piece of <C>stream</C>. With <C>fs.chunks</C> as the <C>stream</C>, the file is read from disk as it is sent, never held whole.</li>
        <li>A file without a <C>content_type</C> is sent as <C>application/octet-stream</C>.</li>
        <li><C>http.post_multipart</C> takes <C>on_progress:</C>, to show <Link href="/docs/networks/http/redirects-and-retries/#how-far-it-has-come">how far an upload has come</Link>.</li>
        <li>A form with no boundary, or cut off, fails with <C>BadMessage</C>.</li>
        <li>Reading the parts needs <C>Net</C>: the rest of the form may still be on its way.</li>
      </ul>
      <Table header={form.header} rows={form.rows} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.3 · forms" />
        <SrcRef file="docs/decisions/0090-forms-read-part-by-part.md" label="decision 0090" />
        <SrcRef file="stdlib/http/multipart.kav" symbol="pub fn form_fields" />
        <SrcRef file="stdlib/http/multipart.kav" symbol="pub fn post_multipart" />
        <SrcRef file={`${TESTS}/http-forms-are-sent-and-read.kav`} label="sent and read, tested" />
        <SrcRef file={`${TESTS}/http-forms-read-part-by-part.kav`} label="part by part, tested" />
      </div>
    </>
  ),
};

export const httpUrlsDoc: LessonDoc = {
  lead: "http.parse_url splits a URL into its scheme, host, port, path, query and fragment, decoded where you need it, and url.text() puts one together again.",
  simple: <>A URL is an address with several lines squeezed into one. Kavach takes it apart into its lines, lets you change one, and writes the address again, so you never cut up the text yourself.</>,
  minutes: 3,
  before: ["networks/http/calling-an-api"],
  body: (
    <>
      <Ex name="http/url-parts" />
      <ul className={list}>
        <li><C>port</C> is the scheme&apos;s own when the URL names none: 443 for <C>https</C> and <C>wss</C>, 80 for <C>http</C> and <C>ws</C>. <C>url.text()</C> writes it only when it is another.</li>
        <li><C>query</C> is a list of <C>Param(name:, value:)</C>, decoded, in order. A name given twice is there twice.</li>
        <li><C>path</C> and <C>fragment</C> stay encoded, as they are sent. <C>http.percent_decode</C> decodes them.</li>
        <li>Only <C>http://</C>, <C>https://</C>, <C>ws://</C> and <C>wss://</C> URLs are taken, by the <Link href="/docs/networks/http/safe-urls-and-headers/">rules a request&apos;s URL follows</Link>. Anything else is <C>BadUrl</C>.</li>
      </ul>
      <H2>A query alone</H2>
      <P>On a server, <C>r.query</C> is the text after the <C>?</C>. <C>http.parse_query</C> splits it:</P>
      <Ex name="http/query-parts" />
      <Table header={query.header} rows={query.rows} wrapFirst />
      <H2>Every field</H2>
      <P>A <C>Url</C> can also be built by hand, from its scheme, host and port:</P>
      <SpecCode file={FILE} number="14.11.3" text="http.parse_url(" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.11.3 · URLs in parts" />
        <SrcRef file="stdlib/http/url.kav" line={46} symbol="pub fn parse_url" />
        <SrcRef file="stdlib/http/url.kav" line={77} symbol="pub fn parse_query" />
        <SrcRef file={`${TESTS}/http-urls-come-apart-and-go-together.kav`} label="tested" />
      </div>
    </>
  ),
};
