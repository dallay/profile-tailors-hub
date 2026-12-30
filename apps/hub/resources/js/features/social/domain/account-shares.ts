/** A channel account as the Publishing page lists it. It never carries a credential. */
export type ChannelAccount = {
    id: string;
    provider: string;
    displayName: string | null;
    avatarUrl?: string | null;
    /** `connected`, or `needs_reconnect` once the provider rejected its credential. */
    health?: string;
    visibility: string;
    mine: boolean;
    canShare: boolean;
    /** Whether members may publish through it; only a shared account has the switch. */
    membersCanPublish: boolean;
    /** Whether the reader may change the switch: owners, on a shared account. */
    canManage: boolean;
};

/** The reader's own private account for a network: the connection their posts are sent through.
 * An account they shared belongs to the workspace now, so it is not their connection. */
export function ownAccount(accounts: ChannelAccount[], network: string): ChannelAccount | undefined {
    return accounts.find((item) => item.provider === network && item.mine && item.visibility === 'private');
}

export type ShareStatus = 'pending' | 'approved' | 'rejected' | 'withdrawn' | 'cancelled';

/** A request to share an account, as its requester and owners see it. */
export type ShareRequest = {
    id: string;
    account: string | null;
    provider: string | null;
    displayName: string | null;
    requester: string;
    mine: boolean;
    status: ShareStatus;
    requestedAt: number;
    decidedAt: number | null;
    canDecide: boolean;
    canWithdraw: boolean;
};

/** A message key and its parameters, which the page translates. */
export type Message = { key: string; params?: Record<string, string | number> };

const providers: Record<string, string> = { linkedin: 'LinkedIn', threads: 'Threads' };
const messages = 'social.accountSharing';

/** The account's profile name, or "LinkedIn account" when the provider sent none. */
export function accountName(account: { provider: string | null; displayName: string | null }): Message {
    if (account.displayName) return { key: `${messages}.name.profile`, params: { name: account.displayName } };
    const provider = account.provider ? (providers[account.provider] ?? account.provider) : undefined;
    if (!provider) return { key: `${messages}.name.disconnected` };
    return { key: `${messages}.name.provider`, params: { provider } };
}

export function shareStatusText(status: ShareStatus): Message {
    return { key: `${messages}.status.${status}` };
}

/** The waiting request for one of the reader's accounts, if any. */
export function waitingFor(account: ChannelAccount, requests: ShareRequest[]): ShareRequest | undefined {
    return requests.find((request) => request.mine && request.account === account.id && request.status === 'pending');
}

const failures: Record<number, string> = { 409: 'conflict', 403: 'forbidden', 404: 'missing' };

/** Words for the HTTP status of a failed share, request, decision or withdrawal (0 when the request
 * never got an answer). The server decides every one. */
export function shareFailure(status: number): Message {
    return { key: `${messages}.failure.${failures[status] ?? 'other'}` };
}

/** What a shared account allows, as members read it. */
export function membersRule(membersCanPublish: boolean): Message {
    return { key: `${messages}.rule.${membersCanPublish ? 'members' : 'owners'}` };
}

/** What turning the switch did, naming the account as the reader already sees it. */
export function switchNotice(membersCanPublish: boolean, name: string): Message {
    return { key: `${messages}.switched.${membersCanPublish ? 'members' : 'owners'}`, params: { name } };
}
