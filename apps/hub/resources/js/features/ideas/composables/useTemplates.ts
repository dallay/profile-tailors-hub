import { router } from '@inertiajs/vue3';
import { computed, ref, type Ref } from 'vue';
import { useRequestErrors } from '@/features/ideas/composables/useRequestErrors';
import type { IdeaTemplate } from '@/features/ideas/domain/templates';
import { post } from '@/lib/workspace-requests';

/** What the template editor saves; `revision` is set when it changes a template that exists. */
export type TemplateInput = {
    title: string;
    icon: string | null;
    description: string;
    body: string;
    private?: boolean;
    revision?: number;
};

/** The templates page's requests. Each one reloads the list from the server afterwards. */
export function useTemplates(workspaceId: Ref<string>, csrfToken: Ref<string>) {
    const busy = ref(false);
    const error = ref<string | null>(null);
    const ideas = computed(() => `/w/${workspaceId.value}/ideas`);
    const { explain } = useRequestErrors('ideas.templates.errors');
    // A retry of "use as idea" from this page saves one idea, should the first answer be lost.
    const page = crypto.randomUUID().slice(0, 8);

    const reload = () =>
        new Promise<void>((resolve) => router.reload({ only: ['library'], onFinish: () => resolve() }));

    /** Runs one request; true when it worked. A failure is shown and the list reloaded. */
    async function run(request: () => Promise<unknown>, after: () => Promise<void> = reload): Promise<boolean> {
        if (busy.value) return false;
        busy.value = true;
        error.value = null;
        try {
            await request();
            await after();
            return true;
        } catch (reason) {
            error.value = explain(reason);
            await reload();
            return false;
        } finally {
            busy.value = false;
        }
    }

    function save(id: string | null, input: TemplateInput) {
        const data = { title: input.title, icon: input.icon, description: input.description, body: input.body };
        const path = id ? `${ideas.value}/templates/${id}` : `${ideas.value}/templates`;
        const sent = id ? { ...data, revision: input.revision } : { ...data, private: input.private ?? false };
        return run(() => post(path, sent, csrfToken.value));
    }

    const remove = (id: string) => run(() => post(`${ideas.value}/templates/${id}/delete`, {}, csrfToken.value));

    /** Starts a new idea from a template, shared or private like the template, and opens the board. */
    function useAsIdea(template: IdeaTemplate) {
        const idea = {
            title: template.title,
            body: template.body,
            private: template.visibility === 'private',
            request_key: `${template.id}:${template.revision}:${page}`,
        };
        return run(
            () => post(ideas.value, idea, csrfToken.value),
            () => new Promise<void>((resolve) => router.visit(ideas.value, { onFinish: () => resolve() })),
        );
    }

    return { busy, error, save, remove, useAsIdea };
}
