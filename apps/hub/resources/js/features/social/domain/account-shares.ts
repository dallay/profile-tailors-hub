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

/** The reader's own account for a network: the connection their posts are sent through. */
export function ownAccount(accounts: ChannelAccount[], network: string): ChannelAccount | undefined {
    const own = accounts.filter((item) => item.provider === network && item.mine);
    return own.find((item) => item.visibility === 'private') ?? own[0];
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

type Words = readonly [string, string];

const providers: Record<string, string> = { linkedin: 'LinkedIn', threads: 'Threads' };

/** The account's profile name, or "LinkedIn account" when the provider sent none. */
export function accountName(account: { provider: string | null; displayName: string | null }): Words {
    if (account.displayName) return [account.displayName, account.displayName];
    const provider = account.provider ? (providers[account.provider] ?? account.provider) : undefined;
    if (!provider) return ['A disconnected account', 'Una cuenta desconectada'];
    return [`${provider} account`, `Cuenta de ${provider}`];
}

const statuses: Record<ShareStatus, Words> = {
    pending: ['Waiting for an owner', 'Esperando a un propietario'],
    approved: ['Shared', 'Compartida'],
    rejected: ['Rejected', 'Rechazada'],
    withdrawn: ['Withdrawn', 'Retirada'],
    cancelled: ['Cancelled: the account was disconnected', 'Cancelada: la cuenta se desconectó'],
};

export function shareStatusText(status: ShareStatus): Words {
    return statuses[status];
}

/** The waiting request for one of the reader's accounts, if any. */
export function waitingFor(account: ChannelAccount, requests: ShareRequest[]): ShareRequest | undefined {
    return requests.find((request) => request.mine && request.account === account.id && request.status === 'pending');
}

/** Words for the HTTP status of a failed share, request, decision or withdrawal (0 when the request
 * never got an answer). The server decides every one. */
export function shareFailure(status: number): Words {
    if (status === 409)
        return [
            'This changed in the meantime, or the workspace already shares this profile. The list now shows where it stands.',
            'Esto cambió mientras tanto, o el espacio ya comparte este perfil. La lista ya muestra su estado actual.',
        ];
    if (status === 403)
        return ['Only a workspace owner can do this.', 'Solo un propietario del espacio puede hacer esto.'];
    if (status === 404)
        return ['This account or request is no longer available.', 'Esta cuenta o solicitud ya no está disponible.'];
    return ['The request could not be completed. Try again.', 'No se pudo completar la solicitud. Inténtalo de nuevo.'];
}

/** What a shared account allows, as members read it. */
export function membersRule(membersCanPublish: boolean): Words {
    return membersCanPublish
        ? ['Members can publish through it', 'Los miembros pueden publicar a través de ella']
        : ['Only owners publish through it', 'Solo los propietarios publican a través de ella'];
}

/** What turning the switch did, naming the account in each language. */
export function switchNotice(membersCanPublish: boolean, name: Words): Words {
    return membersCanPublish
        ? [`Members can now publish through ${name[0]}.`, `Los miembros ya pueden publicar a través de ${name[1]}.`]
        : [
              `Only owners can publish through ${name[0]} now. Posts members scheduled through it will not be sent.`,
              `Ahora solo los propietarios pueden publicar a través de ${name[1]}. Las publicaciones que los miembros programaron a través de ella no se enviarán.`,
          ];
}
