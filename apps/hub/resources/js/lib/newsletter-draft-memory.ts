import type { BodyFormat, NewsletterDocument } from './newsletter-document';

/** The campaign a draft edit belongs to, as the list showed it when the edit began. */
export type EditedCampaign = {
    id: string;
    state: string;
    subject: string;
    body: string;
    body_format?: BodyFormat;
    body_document?: NewsletterDocument | null;
    revision: number;
};

/**
 * What the composer holds: the edited campaign, if any, and what is being written, either as
 * plain text or as a block document.
 */
export type DraftEdit = {
    editing: EditedCampaign | undefined;
    subject: string;
    body: string;
    format: BodyFormat;
    document: NewsletterDocument | undefined;
    revision: number | undefined;
};

export const emptyDraft = (): DraftEdit => ({
    editing: undefined,
    subject: '',
    body: '',
    format: 'text',
    document: undefined,
    revision: undefined,
});

const serialized = (document: NewsletterDocument | null | undefined) => JSON.stringify(document ?? null);

/** True when leaving the composer would lose writing the server has not saved. */
export function hasUnsavedChanges(draft: DraftEdit): boolean {
    if (draft.editing) {
        const savedFormat = draft.editing.body_format ?? 'text';
        if (draft.subject !== draft.editing.subject || draft.format !== savedFormat) return true;
        return draft.format === 'blocks'
            ? serialized(draft.document) !== serialized(draft.editing.body_document)
            : draft.body !== draft.editing.body;
    }
    if (draft.format === 'blocks') return draft.subject.trim() !== '' || draft.document !== undefined;
    return draft.subject.trim() !== '' || draft.body.trim() !== '';
}

/** One unsaved draft per workspace and publication, so a draft can never open in another one. */
export function draftKey(workspaceId: string, publicationId: string) {
    return `${workspaceId}:${publicationId}`;
}

/**
 * Unsaved composer state that survives moving between Newsletters tabs, which remounts the page.
 * It lives only in this browser tab's memory: a reload starts from the saved draft.
 */
export function createDraftMemory() {
    const drafts = new Map<string, DraftEdit>();

    return {
        recall(key: string): DraftEdit {
            return { ...(drafts.get(key) ?? emptyDraft()) };
        },
        remember(key: string, draft: DraftEdit) {
            if (draft.editing || draft.subject !== '' || draft.body !== '' || draft.document !== undefined)
                drafts.set(key, { ...draft });
            else drafts.delete(key);
        },
    };
}
