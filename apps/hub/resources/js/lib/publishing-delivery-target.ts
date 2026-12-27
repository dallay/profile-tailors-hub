type DeliveryTarget = 'live' | 'wiremock' | 'simulated' | null;
type PublishingRequest = Record<string, string | number | null>;

export function refreshPublishingData(reload: (options: { only: string[] }) => void) {
    reload({ only: ['posts', 'connected', 'driver', 'deliveryTarget', 'media', 'accounts', 'accountShares'] });
}

export function submitPublishingRequest<T>(
    send: (data: PublishingRequest) => Promise<T>,
    data: PublishingRequest,
    deliveryTarget: DeliveryTarget,
) {
    return send({ ...data, expected_delivery_target: deliveryTarget });
}
