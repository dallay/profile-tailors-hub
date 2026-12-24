/** The campaign a draft edit belongs to, as the list showed it when the edit began. */
export type EditedCampaign = { id: string; state: string; subject: string; body: string; revision: number };

/** What the composer holds: the edited campaign, if any, and the text being typed. */
export type DraftEdit = {
    editing: EditedCampaign | undefined;
    subject: string;
    body: string;
    revision: number | undefined;
};

export const emptyDraft = (): DraftEdit => ({ editing: undefined, subject: '', body: '', revision: undefined });

/** True when leaving the composer would lose text the server has not saved. */
export function hasUnsavedChanges(draft: DraftEdit): boolean {
    if (draft.editing) return draft.subject !== draft.editing.subject || draft.body !== draft.editing.body;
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
            if (draft.editing || draft.subject !== '' || draft.body !== '') drafts.set(key, { ...draft });
            else drafts.delete(key);
        },
    };
}
