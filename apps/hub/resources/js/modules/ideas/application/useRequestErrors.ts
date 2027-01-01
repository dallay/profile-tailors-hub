import { useI18n } from 'vue-i18n';
import { RequestError } from '@/lib/workspace-requests';

/** Where a page keeps its error messages: the board's, the templates' or the feeds'. */
export type ErrorMessages = 'ideas.errors' | 'ideas.templates.errors' | 'ideas.feeds.errors';

/** The server's first validation message, when it sent one. */
function firstError(reason: unknown): string | undefined {
    const body = reason instanceof RequestError ? reason.body : undefined;
    const errors = (body as { errors?: Record<string, string[] | string> } | undefined)?.errors;
    const first = errors && Object.values(errors)[0];
    return Array.isArray(first) ? first[0] : first;
}

/** Turns a failed request into a sentence for the reader, from the page's own messages. */
export function useRequestErrors(messages: ErrorMessages) {
    const { t } = useI18n();

    function explain(reason: unknown): string {
        const status = reason instanceof RequestError ? reason.status : 0;
        if (status === 409) return t(`${messages}.conflict`);
        if (status === 403) return t(`${messages}.forbidden`);
        if (status === 404) return t(`${messages}.notFound`);
        if (status === 422) return firstError(reason) ?? t(`${messages}.invalid`);
        return t(`${messages}.generic`);
    }

    return { explain };
}
