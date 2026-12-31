/** A template as the templates page lists it. */
export type IdeaTemplate = {
    id: string;
    title: string;
    icon: string | null;
    description: string;
    body: string;
    visibility: 'private' | 'workspace';
    revision: number;
    updatedAt: number;
    author: string;
    mine: boolean;
    canDelete: boolean;
};

export type TemplateLibrary = {
    templates: IdeaTemplate[];
    truncated: boolean;
};

/** Lower case without accents, so "cafe" finds "Café". */
function fold(text: string): string {
    return text
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLowerCase();
}

/** The templates whose name, description or text holds every word of the search, in their order. */
export function searchTemplates<T extends Pick<IdeaTemplate, 'title' | 'body'> & { description?: string }>(
    templates: readonly T[],
    query: string,
): T[] {
    const words = fold(query).split(/\s+/).filter(Boolean);
    if (!words.length) return [...templates];
    return templates.filter((template) => {
        const text = fold(`${template.title}\n${template.description ?? ''}\n${template.body}`);
        return words.every((word) => text.includes(word));
    });
}
