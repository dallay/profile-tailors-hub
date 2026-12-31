import { router } from '@inertiajs/vue3';
import { computed, ref, watch, type Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { moveIdea, type IdeaBoard, type IdeaCard, type IdeaGroup, type TagColor } from '@/features/ideas/domain/board';
import { post, RequestError } from '@/lib/workspace-requests';

/** What the editor saves; `revision` is set when it changes an idea that exists. */
export type IdeaInput = {
    title: string;
    body: string;
    tagIds: string[];
    groupId?: string | null;
    private?: boolean;
    revision?: number;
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

    function explain(reason: unknown): string {
        const status = reason instanceof RequestError ? reason.status : 0;
        if (status === 409) return t('ideas.errors.conflict');
        if (status === 403) return t('ideas.errors.forbidden');
        if (status === 404) return t('ideas.errors.notFound');
        if (status === 422) return firstError(reason) ?? t('ideas.errors.invalid');
        return t('ideas.errors.generic');
    }

    function firstError(reason: unknown): string | undefined {
        const body = reason instanceof RequestError ? reason.body : undefined;
        const errors = (body as { errors?: Record<string, string[] | string> } | undefined)?.errors;
        const first = errors && Object.values(errors)[0];
        return Array.isArray(first) ? first[0] : first;
    }

    function reload(): Promise<void> {
        return new Promise((resolve) => router.reload({ only: ['board'], onFinish: () => resolve() }));
    }

    /** Runs one request; true when it worked. A failure is shown and the board reloaded. */
    async function run(request: () => Promise<unknown>): Promise<boolean> {
        if (busy.value) return false;
        busy.value = true;
        error.value = null;
        try {
            await request();
            await reload();
            return true;
        } catch (reason) {
            error.value = explain(reason);
            await reload();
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

    function save(id: string | null, input: IdeaInput) {
        const data = { title: input.title, body: input.body, tag_ids: input.tagIds };
        return run(() =>
            id
                ? send(`/${id}`, { ...data, revision: input.revision })
                : send('', { ...data, group_id: input.groupId ?? null, private: input.private ?? false }),
        );
    }

    const remove = (id: string) => run(() => send(`/${id}/delete`));

    function move(id: string, groupId: string | null, before: string | null) {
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
            await reload();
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
