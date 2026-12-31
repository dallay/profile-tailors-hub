import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import type { ChannelMap, PublishingChannelKey } from '@/features/social/domain/composer';
import { refreshPublishingData, submitPublishingRequest } from '@/features/social/domain/delivery-target';
import { formatRequestError } from '@/lib/request-errors';
import { post } from '@/lib/workspace-requests';

type Options = {
    workspaceId: () => string;
    channels: () => Partial<ChannelMap>;
    csrf: () => string;
};

/**
 * Connects or disconnects the reader's own profile on a network from anywhere in Social. Each
 * request names that network's own driver and delivery target, not the ones of the page's filter.
 */
export function useChannelConnection(options: Options) {
    const { t } = useI18n();
    const busy = ref(false);
    const error = ref<string | null>(null);

    async function send(action: 'connect' | 'disconnect', network: PublishingChannelKey) {
        const channel = options.channels()[network];
        if (busy.value || !channel) return;
        busy.value = true;
        error.value = null;
        try {
            const result = await submitPublishingRequest(
                (payload) =>
                    post(
                        `/w/${options.workspaceId()}/publishing/${action}?network=${network}`,
                        payload,
                        options.csrf(),
                    ),
                {
                    action,
                    zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
                    request_key: crypto.randomUUID(),
                    driver: channel.driver,
                },
                channel.deliveryTarget,
            );
            if (result.next) {
                window.location.assign(result.next);
                return;
            }
            refreshPublishingData((reload) => router.reload(reload));
        } catch (reason) {
            error.value = formatRequestError(reason, (key) => t(key)).message;
        } finally {
            busy.value = false;
        }
    }

    return {
        busy,
        error,
        connect: (network: PublishingChannelKey) => send('connect', network),
        disconnect: (network: PublishingChannelKey) => send('disconnect', network),
    };
}
