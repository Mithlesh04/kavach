import data from "@/data/packages.json";

/**
 * Kavach's own packages and frameworks, each with its docs and its
 * repository: what to build with once the language is learned.
 */
export function HomePackages() {
  return (
    <section className="mx-auto w-full max-w-[1200px] min-[1600px]:max-w-[1480px] px-8 pb-14 max-md:px-4 max-md:pb-10">
      <h2 className="m-0 mb-2 text-[28px] font-extrabold tracking-tight">Packages and frameworks</h2>
      <p className="m-0 mb-5 max-w-[64ch] text-base text-muted">
        Written in Kavach, each in its own open-source repository, and added to a project as a dependency.
      </p>
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {data.packages.map((p) => (
          <div key={p.name} className="flex flex-col rounded-xl border border-line bg-panel px-5 py-4">
            <p className="m-0 text-[13px] font-bold uppercase tracking-wide text-soft">{p.what}</p>
            <p className="m-0 mb-2 flex items-baseline gap-2 text-lg font-extrabold text-ink">
              {p.name}
              {p.early && <span className="rounded-md border border-line px-1.5 py-px text-[12px] font-bold text-soft">early</span>}
            </p>
            <p className="m-0 mb-3 flex-1 text-[14.5px] leading-relaxed text-muted">{p.text}</p>
            <p className="m-0 flex gap-4 text-[14.5px] font-bold">
              <a href={p.docs} aria-label={`${p.name} docs`}>Docs</a>
              <a href={p.repo} aria-label={`${p.name} on GitHub`}>GitHub</a>
            </p>
          </div>
        ))}
      </div>
    </section>
  );
}
