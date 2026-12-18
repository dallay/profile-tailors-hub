export const newsletterCampaignBodyLimit = 100_000;

export function isCampaignBodyWithinByteLimit(body: string): boolean {
    return new TextEncoder().encode(body.trim()).byteLength <= newsletterCampaignBodyLimit;
}
