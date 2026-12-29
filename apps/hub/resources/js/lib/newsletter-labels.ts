const SEQUENCE_RUN_STATUS_LABELS: Record<string, readonly [string, string]> = {
    queued: ['Queued', 'En cola'],
    running: ['Running', 'En curso'],
    waiting: ['Waiting', 'En espera'],
    completed: ['Completed', 'Completada'],
    cancelled: ['Cancelled', 'Cancelada'],
    failed: ['Failed', 'Fallida'],
};

export function sequenceRunStatusLabel(status: string, translate: (en: string, es: string) => string): string {
    const label = Object.hasOwn(SEQUENCE_RUN_STATUS_LABELS, status) ? SEQUENCE_RUN_STATUS_LABELS[status] : undefined;
    return label ? translate(...label) : status;
}
