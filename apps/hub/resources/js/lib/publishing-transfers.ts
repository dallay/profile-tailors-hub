/** What a transfer would move, as the server's dry run reports it. */
export type TransferBlocker = { code: string; count: number };
export type TransferCounts = {
    posts: number;
    ideas: number;
    media: number;
    connections: number;
    schedules: number;
    blockers: TransferBlocker[];
};
export type TransferStatus = 'pending' | 'rejected' | 'cancelled' | 'applied' | 'undone';
export type TransferRequest = {
    id: string;
    author: string;
    mine: boolean;
    status: TransferStatus;
    preview: TransferCounts;
    requested_at: number;
    decided_at: number | null;
    undone_at: number | null;
    can_decide: boolean;
    can_undo: boolean;
};
export type TransferOverview = { private: TransferCounts; requests: TransferRequest[] };
export type UndoPreview = {
    restore_posts: number;
    restore_media: number;
    kept_posts: number;
    kept_media: number;
    missing: number;
    blockers: TransferBlocker[];
};
type Words = readonly [string, string];

function count(n: number, one: Words, many: Words): Words {
    return n === 1 ? [`1 ${one[0]}`, `1 ${one[1]}`] : [`${n} ${many[0]}`, `${n} ${many[1]}`];
}

const nouns = {
    posts: [
        ['post', 'publicación'],
        ['posts', 'publicaciones'],
    ],
    ideas: [
        ['idea', 'idea'],
        ['ideas', 'ideas'],
    ],
    media: [
        ['image', 'imagen'],
        ['images', 'imágenes'],
    ],
} as const;

/** "2 posts · 1 idea · 1 image", leaving out kinds with nothing to move. */
export function movedSummary(counts: Pick<TransferCounts, 'posts' | 'ideas' | 'media'>): Words {
    const parts = (['posts', 'ideas', 'media'] as const)
        .filter((kind) => counts[kind] > 0)
        .map((kind) => count(counts[kind], nouns[kind][0], nouns[kind][1]));
    if (!parts.length) return ['Nothing', 'Nada'];
    return [parts.map((part) => part[0]).join(' · '), parts.map((part) => part[1]).join(' · ')];
}

const blockers: Record<string, (n: number) => Words> = {
    posts_need_images: (n) => [
        `${n === 1 ? '1 post uses' : `${n} posts use`} a private image you did not select. Select images too.`,
        `${n === 1 ? '1 publicación usa' : `${n} publicaciones usan`} una imagen privada que no seleccionaste. Selecciona también las imágenes.`,
    ],
    images_used_elsewhere: (n) => [
        `${n === 1 ? '1 image is' : `${n} images are`} used by private posts or ideas you did not select. Select those too.`,
        `${n === 1 ? '1 imagen se usa' : `${n} imágenes se usan`} en publicaciones o ideas privadas que no seleccionaste. Selecciónalas también.`,
    ],
    nothing_to_share: () => [
        'Select at least one kind that has private items.',
        'Selecciona al menos un tipo que tenga elementos privados.',
    ],
    author_left: () => [
        'Its author has left the workspace, so these items stay shared.',
        'Su autor dejó el espacio de trabajo, así que estos elementos siguen compartidos.',
    ],
};

/** Words for a blocker code, or `undefined` for one this page does not know. */
export function blockerText(blocker: TransferBlocker): Words | undefined {
    return blockers[blocker.code]?.(blocker.count);
}

const statuses: Record<TransferStatus, Words> = {
    pending: ['Waiting for an owner', 'Esperando a un propietario'],
    rejected: ['Rejected', 'Rechazada'],
    cancelled: ['Cancelled', 'Cancelada'],
    applied: ['Shared', 'Compartida'],
    undone: ['Undone', 'Deshecha'],
};

export function statusText(status: TransferStatus): Words {
    return statuses[status];
}

/** What an undo keeps shared, for the confirmation, or `undefined` when it keeps nothing. */
export function keptSummary(undo: UndoPreview): Words | undefined {
    const kept = undo.kept_posts + undo.kept_media;
    if (!kept && !undo.missing) return undefined;
    const english: string[] = [];
    const spanish: string[] = [];
    if (kept) {
        english.push(`${kept === 1 ? '1 item was' : `${kept} items were`} changed since and stays shared.`);
        spanish.push(
            `${kept === 1 ? '1 elemento cambió' : `${kept} elementos cambiaron`} desde entonces y ${kept === 1 ? 'sigue compartido' : 'siguen compartidos'}.`,
        );
    }
    if (undo.missing) {
        english.push(`${undo.missing === 1 ? '1 item no longer exists' : `${undo.missing} items no longer exist`}.`);
        spanish.push(`${undo.missing === 1 ? '1 elemento ya no existe' : `${undo.missing} elementos ya no existen`}.`);
    }
    return [english.join(' '), spanish.join(' ')];
}
