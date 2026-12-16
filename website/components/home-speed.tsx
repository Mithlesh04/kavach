import fs from "node:fs";
import path from "node:path";
import Link from "next/link";
import { codeHtml } from "./code-block";
import { ratioOf, winsAgainstCpp } from "./ratio";

// The home page's last section: speed, after what an agent may do and what
// the language is. The benchmark itself, read from the repository: what runs
// is what shows. A like-for-like race: no program in it spreads its loop, so
// each side runs on one core.
const race = () => fs.readFileSync(path.join(process.cwd(), "..", "benchmarks", "lookups", "kavach", "dict.kav"), "utf8").trimEnd();

export async function HomeSpeed() {
  const html = await codeHtml(race());
  const cpp = ratioOf("lookups", "dict");
  const python = ratioOf("lookups", "dict", "kavach", "python");
  const record = winsAgainstCpp();
  const ms = (v: number) => v.toLocaleString("en-US");
  return (
    <section className="border-t border-line bg-panel" aria-labelledby="home-speed">
      <div className="mx-auto w-full max-w-[1200px] min-[1600px]:max-w-[1480px] px-8 py-14 max-md:px-4 max-md:py-10">
        <h2 id="home-speed" className="m-0 mb-3 text-[28px] font-extrabold tracking-tight">And it is fast, with every check on</h2>
        <p className="m-0 mb-7 max-w-[64ch] text-base leading-relaxed text-muted">
          Every integer checked, every index checked, no garbage collector, and still faster than C++ in {record.wins} of our{" "}
          {record.total} like-for-like benchmarks, with the losses published too.
        </p>
        <div className="flex flex-wrap items-center gap-10">
          <div className="grid min-w-0 flex-[1_1_360px] grid-cols-1 gap-6">
            {[
              [`${record.wins} of ${record.total}`, "vs C++", "like-for-like benchmarks Kavach wins, each side on the same cores"],
              [`${python.shown}×`, "vs Python", "random reads from a 2-million-entry dict: one cache miss per lookup"],
              ["100%", "checked", "every integer operation and list index is checked at these speeds"],
            ].map(([big, small, text]) => (
              <div key={big}>
                <p className="m-0 text-[34px] font-extrabold tracking-tight text-ink">
                  {big} <span className="text-base font-semibold text-soft">{small}</span>
                </p>
                <p className="m-0 mt-1 text-[14.5px] leading-normal text-muted">{text}</p>
              </div>
            ))}
            <div>
              <Link href="/docs/benchmarks/" className="inline-block rounded-[10px] border border-line px-6 py-[13px] text-[15.5px] font-bold text-ink no-underline">
                See the numbers
              </Link>
            </div>
          </div>
          <figure className="m-0 min-w-0 flex-[1_1_460px] overflow-hidden rounded-xl border border-[#2b2721] bg-[#100e0c]">
            <figcaption className="border-b border-[#2b2721] px-5 py-2.5 font-mono text-xs text-[#a39a8b]">dict.kav</figcaption>
            <div
              className="code-body px-5 py-[18px] font-mono text-[13px] leading-[1.75] max-sm:px-4 max-sm:text-[12.5px] [&>pre]:m-0 [&>pre]:w-0 [&>pre]:min-w-full [&>pre]:overflow-x-auto [&>pre]:bg-transparent!"
              dangerouslySetInnerHTML={{ __html: html }}
            />
            <div className="flex flex-wrap gap-[18px] border-t border-[#2b2721] px-5 py-3 font-mono text-[12.5px]">
              <span className="text-[#9bb97f]">kavach {ms(cpp.ours.value)} ms</span>
              <span className="text-[#a39a8b]">g++ -O2 {ms(cpp.theirs.value)} ms</span>
              <span className="text-[#e6a23c]">
                {cpp.shown}× faster than g++ -O2, both on one core: 20 million reads from a 2-million-entry map, every read and every
                multiply still checked
              </span>
            </div>
          </figure>
        </div>
      </div>
    </section>
  );
}
