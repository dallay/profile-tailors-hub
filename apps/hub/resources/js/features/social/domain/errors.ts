/** Error codes a publication can store; each has words under `social.delivery.<code>`. */
const codes = new Set([
    'access_check',
    'access_revoked',
    'author_left',
    'check_provider',
    'container',
    'disabled',
    'https_required',
    'image',
    'rate_limit',
    'reconnect',
    'rejected',
    'target_changed',
]);

/** The message key for a stored delivery error, or undefined for a code the page should show as it is. */
export function deliveryError(code: string): string | undefined {
    return codes.has(code) ? `social.delivery.${code}` : undefined;
}
