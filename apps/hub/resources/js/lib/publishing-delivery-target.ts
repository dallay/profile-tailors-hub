type DeliveryTarget = 'live' | 'wiremock' | 'simulated' | null;
type PublishingRequest = Record<string, string | number | string[] | null>;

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
            'accountShares',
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
