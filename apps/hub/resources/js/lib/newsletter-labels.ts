const SEQUENCE_RUN_STATUS_KEYS: Record<string, string> = {
    queued: 'newsletters.workflows.status.queued',
    running: 'newsletters.workflows.status.running',
    waiting: 'newsletters.workflows.status.waiting',
    completed: 'newsletters.workflows.status.completed',
    cancelled: 'newsletters.workflows.status.cancelled',
    failed: 'newsletters.workflows.status.failed',
};

export function sequenceRunStatusKey(status: string): string {
    return Object.hasOwn(SEQUENCE_RUN_STATUS_KEYS, status) ? SEQUENCE_RUN_STATUS_KEYS[status] : status;
}
