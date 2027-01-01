import { parse } from 'yaml';

export type Update = { date: string; slug: string; title: string; summary: string };

// Ship only the recent summaries. The full articles live on the public site.
type FileReader = {
    readdirSync(dir: URL): string[];
    readFileSync(file: URL, encoding: 'utf8'): string;
};

export function recentUpdates(locale: 'en' | 'es', fs: FileReader): Update[] {
    const dir = new URL(`../../marketing/src/content/changelog/${locale}/`, import.meta.url);
    return fs
        .readdirSync(dir)
        .filter((name) => name.endsWith('.md'))
        .map((name) => {
            const header = /^---\r?\n([\s\S]*?)\r?\n---\r?\n/.exec(fs.readFileSync(new URL(name, dir), 'utf8'));
            if (!header) throw new Error(`Missing changelog metadata in ${name}`);
            const { date, slug, title, summary } = parse(header[1]) as Update;
            return { date, slug, title, summary };
        })
        .sort((a, b) => b.date.localeCompare(a.date) || b.slug.localeCompare(a.slug))
        .slice(0, 5);
}
