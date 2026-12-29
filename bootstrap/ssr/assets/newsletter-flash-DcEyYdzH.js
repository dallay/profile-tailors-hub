// resources/js/lib/newsletter-flash.ts
var newsletterFlashCodes = [
    "campaign_queued",
    "campaign_saved",
    "subscriber_added",
    "subscriber_unsubscribed",
    "subscription_confirmed",
    "subscription_requested",
    "unsubscribed",
];

function readNewsletterFlash(value) {
    if (typeof value !== "object" || value === null) return void 0;
    const flash = value;
    if (flash.kind !== "success" || typeof flash.code !== "string") return void 0;
    if (!newsletterFlashCodes.includes(flash.code)) return void 0;
    return {
        kind: "success",
        code: flash.code,
    };
}

export {readNewsletterFlash as t};

//# sourceMappingURL=newsletter-flash-DcEyYdzH.js.map
