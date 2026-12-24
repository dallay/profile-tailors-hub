import type { NewsletterTab } from './application-navigation';

export type SetupStepId = 'identity' | 'sender' | 'template' | 'subscribers' | 'first-issue';

export type SetupStep = { id: SetupStepId; done: boolean; tab: NewsletterTab };

export type SetupInput = {
    description: string;
    senderDomainStatus: string | null;
    templates: number;
    subscribers: number;
    deliveries: number;
};

/**
 * The first-run steps of a publication, read from the data the page already has. A step is done
 * only when the record that proves it exists: a custom sender counts once its domain is verified.
 */
export function setupSteps(input: SetupInput): SetupStep[] {
    return [
        { id: 'identity', done: input.description.trim() !== '', tab: 'appearance' },
        { id: 'sender', done: input.senderDomainStatus === 'verified', tab: 'sending' },
        { id: 'template', done: input.templates > 0, tab: 'templates' },
        { id: 'subscribers', done: input.subscribers > 0, tab: 'subscribers' },
        { id: 'first-issue', done: input.deliveries > 0, tab: 'issues' },
    ];
}

/** A whole-number percentage, or null when there is nothing to divide by. */
export function percentOf(part: number, whole: number): number | null {
    if (!Number.isFinite(part) || !Number.isFinite(whole) || whole <= 0) return null;
    return Math.round((part / whole) * 100);
}

export type DeliveryCounts = {
    sent: number;
    pending: number;
    uncertain: number;
    failed: number;
    suppressed: number;
};

/** Every delivery record of the publication, whatever its state. */
export function deliveryRecords(counts: DeliveryCounts): number {
    return counts.sent + counts.pending + counts.uncertain + counts.failed + counts.suppressed;
}
