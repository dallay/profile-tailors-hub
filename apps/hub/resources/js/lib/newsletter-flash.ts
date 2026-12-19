const newsletterFlashCodes = [
    'campaign_queued',
    'campaign_saved',
    'subscriber_added',
    'subscriber_unsubscribed',
    'subscription_confirmed',
    'subscription_requested',
    'unsubscribed',
] as const;

export type NewsletterFlashCode = (typeof newsletterFlashCodes)[number];

export type NewsletterFlash = {
    kind: 'success';
    code: NewsletterFlashCode;
};

export function readNewsletterFlash(value: unknown): NewsletterFlash | undefined {
    if (typeof value !== 'object' || value === null) return undefined;

    const flash = value as Record<string, unknown>;
    if (flash.kind !== 'success' || typeof flash.code !== 'string') return undefined;
    if (!newsletterFlashCodes.includes(flash.code as NewsletterFlashCode)) return undefined;

    return { kind: 'success', code: flash.code as NewsletterFlashCode };
}
