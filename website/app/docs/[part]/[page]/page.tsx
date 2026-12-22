import { DocPage } from "@/components/doc-page";
import { lessonMeta } from "@/lib/page-meta";
import { visibleNodes } from "@/lib/site";

type Params = { params: Promise<{ part: string; page: string }> };

export function generateStaticParams() {
  return visibleNodes()
    .filter((n) => !n.sub)
    .map((n) => ({ part: n.part.slug, page: n.page.slug }));
}

export async function generateMetadata({ params }: Params) {
  const { part, page } = await params;
  return lessonMeta(`${part}/${page}`);
}

export default async function Page({ params }: Params) {
  const { part, page } = await params;
  return <DocPage nodeKey={`${part}/${page}`} />;
}
