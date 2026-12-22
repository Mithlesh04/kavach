import { DocPage } from "@/components/doc-page";
import { lessonMeta } from "@/lib/page-meta";
import { visibleNodes } from "@/lib/site";

type Params = { params: Promise<{ part: string; page: string; sub: string }> };

export function generateStaticParams() {
  return visibleNodes()
    .filter((n) => n.sub)
    .map((n) => ({ part: n.part.slug, page: n.page.slug, sub: n.sub!.slug }));
}

export async function generateMetadata({ params }: Params) {
  const { part, page, sub } = await params;
  return lessonMeta(`${part}/${page}/${sub}`);
}

export default async function Page({ params }: Params) {
  const { part, page, sub } = await params;
  return <DocPage nodeKey={`${part}/${page}/${sub}`} />;
}
