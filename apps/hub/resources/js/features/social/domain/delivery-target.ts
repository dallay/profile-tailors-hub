type DeliveryTarget = 'live' | 'wiremock' | 'simulated' | null;
export type ThreadItemPayload = { body: string; media_ids: string[] };
export type PublishingRequest = Record<string, string | number | string[] | ThreadItemPayload[] | null>;

export function refreshPublishingData(reload: (options: { only: string[] }) => void) {
    reload({
        only: [
            'posts',
            'nextCursor',
            'postCounts',
            'calendar',
            'heldSlots',
            'connected',
            'driver',
            'deliveryTarget',
            'accounts',
            'channels',
        ],
    });
}

export function submitPublishingRequest<T>(
    send: (data: PublishingRequest) => Promise<T>,
    data: PublishingRequest,
    deliveryTarget: DeliveryTarget,
) {
    return send({ ...data, expected_delivery_target: deliveryTarget });
}
