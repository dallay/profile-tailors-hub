import { post } from '@/lib/workspace-requests';

/** Accounts already reported in this tab: one report each is enough, the server does the rest. */
const reported = new Set<string>();

/**
 * Reports a channel account whose picture no longer loads, so the scheduled refresh reads its
 * profile early. The server ignores a report within a day of the last read, and nothing waits on it.
 */
export function useProfileRefresh(workspaceId: () => string, csrf: () => string) {
    return function report(account: string | undefined) {
        if (!account || reported.has(account)) return;
        reported.add(account);
        void post(`/w/${workspaceId()}/publishing/accounts/${account}/profile`, {}, csrf()).catch(() => {
            reported.delete(account);
        });
    };
}
