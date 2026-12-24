import Link from "next/link";
import { RaceChart } from "@/components/race-chart";
import { winsAgainstCpp } from "@/components/ratio";
import { SrcRef } from "@/components/src-ref";
import { VerifyBlock } from "@/components/verify-block";
import benchmarks from "@/data/benchmarks.json";
import { pageMeta, SITE_KEYWORDS } from "@/lib/page-meta";
import { fileFigure, fileTables } from "@/lib/spec-tables";

export const metadata = pageMeta(
  "Benchmarks",
  "Every Kavach benchmark in one place: whole programs on one machine against C++, Python, Go and C#, wins and losses, each with one command to reproduce it.",
  "/docs/benchmarks/",
  "benchmarks",
  ["Kavach benchmarks", "Kavach vs C++", "Kavach vs Python", "Kavach vs Go", "Kavach vs C#", "programming language benchmarks", ...SITE_KEYWORDS],
);

// Suites in reading order, each with the course page that explains how Kavach gets there.
const order: [suite: string, explained: string, href: string][] = [
  ["loops", "Loops on all cores", "/docs/speed/loops-on-all-cores/"],
  ["math", "Loops on all cores", "/docs/speed/loops-on-all-cores/"],
  ["chains", "Method chains", "/docs/types/method-chains/"],
  ["everyday", "Functions as values", "/docs/functions/functions-as-values/"],
  ["lookups", "Dicts", "/docs/collections/dicts/"],
  ["sizes", "As data grows", "/docs/speed/as-data-grows/"],
  ["json", "JSON", "/docs/standard-library/json/"],
  ["bytes", "Byte-packed lists", "/docs/speed/byte-packed-lists/"],
  ["tasks", "Tasks", "/docs/concurrency/tasks/"],
  ["channels", "Channels", "/docs/concurrency/channels/"],
  ["net", "HTTP", "/docs/networks/http/"],
  ["net-clients", "Tasks", "/docs/concurrency/tasks/"],
  ["gpu", "On the GPU", "/docs/speed/gpu/"],
];

// The machine every suite ran on, from benchmarks/README.md's "The machine".
const machine = (() => {
  const t = fileTables("benchmarks/README.md").find((x) => x.header.join("|") === "Part|What it is");
  if (!t) throw new Error("benchmarks/README.md: no machine table (Part | What it is)");
  return t;
})();
const machineSays = fileFigure("benchmarks/README.md", /## The machine\r?\n\r?\n([^\r\n]+?):?\r?\n/).replace(/:$/, "") + ".";

type Suite = { title: string; environment: string; measured: string | null; benchmarks: Record<string, unknown> };
const suites = benchmarks.suites as Record<string, Suite>;

export default function BenchmarksPage() {
  const { wins, total, left, waiting, noCpp } = winsAgainstCpp();
  const missing = Object.keys(suites).filter((s) => !order.some(([o]) => o === s));
  if (missing.length) throw new Error(`benchmarks page: suites not in its order: ${missing.join(", ")}`);
  const count = Object.values(suites).reduce((n, s) => n + Object.keys(s.benchmarks).length, 0);
  const gpu = Object.keys(suites.gpu?.benchmarks ?? {}).length;
  // The sentences below account for every benchmark, so the numbers must add up.
  if (total + waiting + left + gpu + noCpp !== count) throw new Error("benchmarks page: the counts don't add up to every benchmark");

  return (
    <div className="px-10 pb-12 pt-[30px] max-md:px-5 max-sm:px-4 max-sm:pt-5" data-pagefind-meta="title:Benchmarks">
      <h1 className="m-0 mb-2 text-[38px] font-extrabold tracking-tight max-md:text-3xl">Benchmarks</h1>
      <p className="m-0 mb-6 max-w-[64ch] text-[17px] leading-relaxed text-muted">
        {count} benchmarks, each written in Kavach and in one or more of C++, Python, Go and C#, run on one machine. Kavach is faster than
        C++ in <strong className="text-ink">{wins} of the {total}</strong> that are like for like, and the others are here too.
      </p>
      <p className="m-0 mb-6 max-w-[64ch] text-[15px] leading-relaxed text-muted">
        {waiting + left} more are not counted. In {waiting}, a side is still to measure: most used to compare Kavach on all
        cores with C++ on one, so they are being run again with both sides on one core, and both on all cores. In {left},
        the two sides don&apos;t do the same work. Their charts say so and name no winner. The GPU races aren&apos;t
        counted either ({gpu}), as a GPU against a processor isn&apos;t the same cores, nor are the {noCpp} that have no C++
        version, such as the JSON races against Python.
      </p>
      <p className="m-0 mb-6 max-w-[64ch] text-[15px] leading-relaxed text-muted">
        A Linux server has run almost every race against C++ since then, though not the GPU&apos;s, with both sides on one core or
        both on all: see <SrcRef file="benchmarks/sweep.md" label="every suite on the server" />. It is a busier and
        different machine, so its times aren&apos;t mixed with the ones here.
      </p>

      <section aria-label="How these are measured" className="mb-8 rounded-xl border border-line bg-panel px-6 py-5 text-[15px] leading-relaxed">
        <h2 className="m-0 mb-2 text-lg font-extrabold">How these are measured</h2>
        <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5 text-muted">
          <li>The same algorithm in every language, written the way a fluent programmer would.</li>
          <li>Most times are of a whole program, start to finish. The JSON steps, the tasks and the GPU maps time themselves inside their program.</li>
          <li>Each figure is picked from several runs, as the line under its suite&apos;s title or its README says. Runs vary by about 10%, so read two close bars as level.</li>
          <li>Like for like: both sides on one core, or both on several. Where the cores differ, the bars&apos; names say what each side ran on.</li>
          <li>In pipe and pingpong, two tasks talk to each other. Kavach runs both on one core; C++ gives each a thread, so it may use two.</li>
          <li>Every number is read from the benchmark&apos;s README, where each run is recorded, never typed into this page.</li>
          <li>Each suite ends with one command to run it yourself.</li>
          <li>
            In a race, every bar fills at the <strong className="text-ink">same speed</strong>: milliseconds to scale, so the
            first to finish is the fastest.
          </li>
        </ul>
        <h3 className="m-0 mb-1 mt-4 text-base font-extrabold">The machine</h3>
        <p className="m-0 mb-2 text-muted">{machineSays}</p>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[14.5px]">
            <tbody>
              {machine.rows.map(([part, what]) => (
                <tr key={part} className="border-b border-line align-top">
                  <td className="py-1.5 pr-4 font-semibold whitespace-nowrap text-ink">{part}</td>
                  <td className="py-1.5 text-muted">{what}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className="mt-3"><SrcRef file="benchmarks/README.md" label="the rules, the code, the raw numbers" /></div>
      </section>

      <nav aria-label="Suites" className="mb-10 flex flex-wrap gap-2">
        {order.map(([id]) => (
          <a key={id} href={`#${id}`} className="rounded-full border border-line bg-panel px-3.5 py-1.5 text-[13px] font-semibold text-ink no-underline">
            {suites[id].title}
          </a>
        ))}
      </nav>

      {order.map(([id, explained, href]) => {
        const s = suites[id];
        const ids = Object.keys(s.benchmarks);
        return (
          <section key={id} id={id} aria-label={s.title} className="mb-12 scroll-mt-4">
            <h2 className="m-0 mb-1 text-[26px] font-extrabold tracking-tight">{s.title}</h2>
            <p className="m-0 mb-4 text-[13px] text-soft">
              {s.environment}
              {s.measured ? ` · measured ${s.measured}` : ""} ·{" "}
              <Link href={href}>how Kavach does it: {explained}</Link>
            </p>
            <div className="flex flex-col gap-6">
              {ids.map((b) => (
                <RaceChart key={b} suite={id} id={b} />
              ))}
              <VerifyBlock suite={id} id={ids[0]} />
            </div>
          </section>
        );
      })}
    </div>
  );
}
