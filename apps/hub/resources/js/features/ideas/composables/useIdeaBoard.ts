import { router } from '@inertiajs/vue3';
import { computed, ref, watch, type Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { moveIdea, type IdeaBoard, type IdeaCard, type IdeaGroup, type TagColor } from '@/features/ideas/domain/board';
import { useRequestErrors } from '@/features/ideas/composables/useRequestErrors';
import { post, RequestError } from '@/lib/workspace-requests';

/** What the editor saves; `revision` is set when it changes an idea that exists. */
export type IdeaInput = {
    title: string;
    body: string;
    tagIds: string[];
    mediaIds: string[];
    /** The column: always for a new idea, and for an edit only when it moves there. */
    groupId?: string | null;
    private?: boolean;
    revision?: number;
    /** Where a new idea came from, such as a feed article. */
    sourceUrl?: string | null;
};

export type IdeaDetail = {
    id: string;
    title: string;
    body: string;
    groupId: string | null;
    revision: number;
    visibility: 'private' | 'workspace';
    sourceUrl: string | null;
    tagIds: string[];
    mediaIds: string[];
};

/** The board's requests. Each one reloads the board from the server, the one source of truth. */
export function useIdeaBoard(workspaceId: Ref<string>, board: Ref<IdeaBoard>, csrfToken: Ref<string>) {
    const { t } = useI18n();
    const busy = ref(false);
    const error = ref<string | null>(null);
    // A move shows at once; the next reload replaces it with what the server saved.
    const ideas = ref<IdeaCard[]>([...board.value.ideas]);
    watch(
        () => board.value.ideas,
        (fresh) => {
            ideas.value = [...fresh];
        },
    );
    const shown = computed<IdeaBoard>(() => ({ ...board.value, ideas: ideas.value }));
    const base = computed(() => `/w/${workspaceId.value}/ideas`);
    const { explain } = useRequestErrors('ideas.errors');

    /** Asks the server for the board again; false when no new board arrived. */
    function reload(): Promise<boolean> {
        return new Promise((resolve) => {
            let arrived = false;
            router.reload({
                only: ['board'],
                onSuccess: () => {
                    arrived = true;
                },
                onFinish: () => resolve(arrived),
            });
        });
    }

    /** Reloads the board; without a new one, drops any unconfirmed move and says so. */
    async function refresh() {
        if (await reload()) return;
        ideas.value = [...board.value.ideas];
        error.value ??= t('ideas.errors.generic');
    }

    /** Runs one request; true when it worked. A failure is shown and the board reloaded. */
    async function run(request: () => Promise<unknown>): Promise<boolean> {
        if (busy.value) return false;
        busy.value = true;
        error.value = null;
        try {
            await request();
            await refresh();
            return true;
        } catch (reason) {
            error.value = explain(reason);
            await refresh();
            return false;
        } finally {
            busy.value = false;
        }
    }

    const send = <T = unknown>(path: string, data: Record<string, unknown> = {}) =>
        post<T>(`${base.value}${path}`, data, csrfToken.value);

    async function load(id: string): Promise<IdeaDetail | null> {
        error.value = null;
        try {
            const response = await fetch(`${base.value}/${id}`, { headers: { Accept: 'application/json' } });
            if (!response.ok) throw new RequestError(response.status, response.statusText);
            return ((await response.json()) as { idea: IdeaDetail }).idea;
        } catch (reason) {
            error.value = explain(reason);
            return null;
        }
    }

    let creationAttempt: { fingerprint: string; key: string } | undefined;

    function save(id: string | null, input: IdeaInput, editorSession: number) {
        const data = { title: input.title, body: input.body, tag_ids: input.tagIds, media_ids: input.mediaIds };
        return run(async () => {
            if (id) {
                // Moving is its own request and leaves the revision alone, so it goes first: if it
                // fails nothing is saved, and a retry from the open editor still holds a current
                // revision. Saving first would bump the revision and make every retry a 409.
                if (input.groupId !== undefined)
                    await send(`/${id}/placement`, { group_id: input.groupId, before: null });
                await send(`/${id}`, { ...data, revision: input.revision });
                return;
            }

            const creation = {
                ...data,
                group_id: input.groupId ?? null,
                private: input.private ?? false,
                source_url: input.sourceUrl ?? null,
            };
            const fingerprint = JSON.stringify([workspaceId.value, editorSession, creation]);
            if (creationAttempt?.fingerprint !== fingerprint) {
                creationAttempt = { fingerprint, key: crypto.randomUUID() };
            }
            return send('', { ...creation, request_key: creationAttempt.key });
        });
    }

    const remove = (id: string) => run(() => send(`/${id}/delete`));

    async function move(id: string, groupId: string | null, before: string | null) {
        // One move at a time: a second one shown now would never be sent.
        if (busy.value) return false;
        ideas.value = moveIdea(ideas.value, id, groupId, before);
        return run(() => send(`/${id}/placement`, { group_id: groupId, before }));
    }

    const createGroup = (name: string) => run(() => send('/groups', { name }));
    const renameGroup = (group: IdeaGroup, name: string) => run(() => send(`/groups/${group.id}`, { name }));
    const deleteGroup = (group: IdeaGroup) => run(() => send(`/groups/${group.id}/delete`));

    /** Adds a tag and returns its id, or null when the server refused it. */
    async function createTag(name: string, color: TagColor): Promise<string | null> {
        error.value = null;
        try {
            const created = await send<{ id: string }>('/tags', { name, color });
            await refresh();
            return created.id;
        } catch (reason) {
            error.value = explain(reason);
            return null;
        }
    }

    const deleteTag = (id: string) => run(() => send(`/tags/${id}/delete`));

    return {
        board: shown,
        busy,
        error,
        load,
        save,
        remove,
        move,
        createGroup,
        renameGroup,
        deleteGroup,
        createTag,
        deleteTag,
    };
}
