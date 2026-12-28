export class RequestError extends Error {
    constructor(
        public status: number,
        message: string,
        /** The JSON the server sent with the error, when it sent any. */
        public body?: unknown,
    ) {
        super(message);
    }
}

export async function post<T = { next?: string; path?: string }>(
    url: string,
    data: Record<string, string | number | boolean | string[] | null>,
    csrfToken: string,
): Promise<T> {
    const response = await fetch(url, {
        method: 'POST',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            'X-CSRF-TOKEN': csrfToken,
        },
        body: JSON.stringify(data),
    });
    if (!response.ok) {
        const messages: Record<number, string> = {
            403: 'This action is not permitted. Check your password if confirmation was required.',
            404: 'This workspace or invitation is no longer available.',
            409: 'This action conflicts with the workspace’s current membership.',
            422: 'Check the information you entered and try again.',
            429: 'Too many attempts. Please wait before trying again.',
        };
        const body: unknown = await response.json().catch(() => undefined);
        throw new RequestError(
            response.status,
            messages[response.status] || 'The request could not be completed.',
            body,
        );
    }
    return response.json() as Promise<T>;
}

export function message(error: unknown): string {
    return error instanceof Error ? error.message : 'Something went wrong.';
}
