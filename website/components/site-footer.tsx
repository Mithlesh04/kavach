import project from "@/data/project.json";
import versions from "@/data/versions.json";

/** The four ways to take part, each with the place it happens. */
const ways: { title: string; text: string; go: string; href: string }[] = [
  { title: "Curious?", text: "Ask anything about Kavach. No question is too small.", go: "Ask a question", href: `${versions.repo}/discussions` },
  { title: "Found a bug?", text: "Send a small program that shows it, and what kavach --version prints.", go: "Report a bug", href: `${versions.repo}/issues/new/choose` },
  { title: "Have an opinion?", text: "Tell us what confused you, what you miss, or what you would build.", go: "Give feedback", href: `${versions.repo}/discussions` },
  { title: "Want to help?", text: "Kavach is open source. Fix a page, write a test, or take a task.", go: "Contribute", href: `${versions.repo}/blob/main/CONTRIBUTING.md` },
];

/**
 * The footer of every page: how to take part (ask, report, tell, help), then
 * who makes Kavach, where its source is, its social channels, its license.
 */
export function SiteFooter({ width = "max-w-[1200px]" }: { width?: string }) {
  return (
    <footer className="mt-auto border-t border-line bg-panel">
      <section aria-labelledby="take-part" className={`mx-auto w-full ${width} px-8 pt-9 pb-7 max-lg:px-4`}>
        <h2 id="take-part" className="m-0 text-[21px] font-extrabold tracking-tight text-ink">Kavach is built in the open. Take part.</h2>
        <div className="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
          {ways.map((w) => (
            <a
              key={w.go}
              href={w.href}
              className="group flex flex-col gap-1 rounded-xl border border-line bg-bg px-5 py-4 no-underline transition-colors hover:border-accent focus-visible:border-accent"
            >
              <span className="text-[15.5px] font-extrabold text-ink">{w.title}</span>
              <span className="text-[14px] leading-relaxed text-muted">{w.text}</span>
              <span className="mt-auto pt-2 text-[14.5px] font-bold text-accent-text group-hover:underline">{w.go} →</span>
            </a>
          ))}
        </div>
        <p className="m-0 mt-4 text-[13.5px] text-soft">
          Found a security problem? Please <a href={`${versions.repo}/blob/main/SECURITY.md`} className="font-semibold">report it in private</a>, not as an issue.
        </p>
      </section>
      <div className="border-t border-line">
      <div className={`mx-auto flex w-full ${width} flex-wrap items-center gap-x-6 gap-y-2 px-8 py-6 text-[13.5px] text-soft max-lg:px-4`}>
        <span className="font-bold text-muted">
          Kavach <span lang="hi">{project.nameHindi}</span>
        </span>
        <span>
          Created and led by{" "}
          <a href={project.lead.url} className="font-semibold">
            {project.lead.name}
          </a>{" "}
          (<a href={project.lead.linkedin}>LinkedIn</a>), who writes this course
        </span>
        <span className="flex-1" />
        <a href={versions.repo}>GitHub</a>
        <a href={`${versions.repo}/tree/main/docs/spec`}>Language spec</a>
        <a href="/llms.txt" title="Every page, listed for AI tools">llms.txt</a>
        {project.social.map((s) => (
          <a key={s.name} href={s.url} rel="me">
            {s.name}
          </a>
        ))}
        <span>Open source · Apache-2.0 or MIT</span>
      </div>
      </div>
    </footer>
  );
}
