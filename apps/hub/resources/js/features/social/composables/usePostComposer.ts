import type { CalendarDate } from '@internationalized/date';
import { usePage } from '@inertiajs/vue3';
import { computed, inject, type InjectionKey, provide, ref, type Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { calendarDate } from '@/features/social/domain/calendar';
import {
    channelNetworks,
    anyChannelConfirmsPublish,
    channelDisplayName,
    disconnectedChannels,
    evaluateChannels,
    formatBatchErrors,
    postText,
    unqueueableChannels,
    type ChannelMap,
    type DeliveryTarget,
    type PublishingCapability,
    type PublishingChannelKey,
    type PublishingNetworkFilter,
    type ScheduleMode,
} from '@/features/social/domain/composer';
import { submitPublishingRequest } from '@/features/social/domain/delivery-target';
import type { PublishingPost } from '@/features/social/domain/posts';
import { nextFreeSlot as queueSlotAfter } from '@/features/social/domain/queue';
import { instant, wallTime } from '@/features/social/domain/time';
import type { PublishingView } from '@/lib/application-navigation';
import { t as legacyT } from '@/lib/locale';
import { formatRequestError, type RequestErrorRecovery } from '@/lib/request-errors';
import { post, RequestError } from '@/lib/workspace-requests';

export type CopyTab = 'shared' | PublishingChannelKey;

type ComposerSource = {
    activeWorkspace: { id: string };
    network: PublishingNetworkFilter;
    channels: ChannelMap;
    capabilities: PublishingCapability;
    csrfToken: string;
    driver: string;
    deliveryTarget: DeliveryTarget;
};

type ComposerContext = {
    zone: Ref<string>;
    cursor: Ref<CalendarDate>;
    networkName: Ref<string>;
    setView: (next: PublishingView) => void;
    refresh: () => void;
};

type ActionErrorState = {
    message: string;
    recovery: RequestErrorRecovery;
    action?: string;
};

export type PostComposer = ReturnType<typeof usePostComposer>;

const postComposerKey: InjectionKey<PostComposer> = Symbol('PostComposer');

/** The post composer: what is being written, for which channels and when, and how it is sent. */
export function usePostComposer(
    props: ComposerSource,
    { zone, cursor, networkName, setView, refresh }: ComposerContext,
) {
    const page = usePage<{ accountName?: string }>();
    const { t } = useI18n();
    const base = computed(() => '/w/' + props.activeWorkspace.id + '/publishing/');
    const busy = ref(false),
        open = ref(false),
        error = ref<ActionErrorState | null>(null),
        body = ref(''),
        local = ref('');
    const mediaIds = ref<string[]>([]);
    const selected = ref<PublishingPost>();
    const selectedChannels = ref<PublishingChannelKey[]>(['linkedin']);
    const channelOverrides = ref<Partial<Record<PublishingChannelKey, string | undefined>>>({});
    const activeCopyTab = ref<CopyTab>('shared');
    const composerPanel = ref<'edit' | 'preview'>('edit');
    const scheduleMode = ref<ScheduleMode>('custom');
    const confirmPublish = ref(false);
    let requestKey = '';
    let connectTarget: PublishingChannelKey | undefined;

    const errorActionLabel = computed(() => {
        if (!error.value) return undefined;
        if (error.value.recovery === 'refresh') return t('social.page.recovery.refresh');
        if (error.value.recovery === 'retry' && error.value.action) return t('social.page.recovery.retry');
        return undefined;
    });

    function recoverFromError() {
        if (!error.value) return;
        const { recovery, action } = error.value;
        error.value = null;
        if (recovery === 'refresh') {
            refresh();
        } else if (recovery === 'retry' && action) {
            void submit(action);
        }
    }

    const composerChannels = computed<PublishingChannelKey[]>(() =>
        selected.value ? [selected.value.network] : selectedChannels.value,
    );
    const channelCapabilities = computed(() => ({
        linkedin: props.channels.linkedin.capabilities,
        threads: props.channels.threads.capabilities,
    }));
    const channelEvaluations = computed(() =>
        evaluateChannels(composerChannels.value, body.value, channelOverrides.value, channelCapabilities.value),
    );
    const activeChannelKey = computed<PublishingChannelKey>(() => {
        if (selected.value) return selected.value.network;
        if (activeCopyTab.value !== 'shared') return activeCopyTab.value;
        return composerChannels.value[0] ?? 'linkedin';
    });
    const activeTabCustomized = computed(
        () => activeCopyTab.value !== 'shared' && channelOverrides.value[activeCopyTab.value] !== undefined,
    );
    const activeCopyText = computed({
        get: () => {
            if (selected.value || activeCopyTab.value === 'shared') return body.value;
            return channelOverrides.value[activeCopyTab.value] ?? body.value;
        },
        set: (value: string) => {
            if (selected.value || activeCopyTab.value === 'shared') {
                body.value = value;
                return;
            }
            channelOverrides.value = { ...channelOverrides.value, [activeCopyTab.value]: value };
        },
    });
    const activeTextStatus = computed(() => {
        if (!selected.value && activeCopyTab.value === 'shared') {
            const strictestMax = composerChannels.value.length
                ? Math.min(...composerChannels.value.map((net) => props.channels[net].capabilities.maxCharacters))
                : props.capabilities.maxCharacters;
            return postText(body.value, { maxCharacters: strictestMax });
        }
        return postText(activeCopyText.value, props.channels[activeChannelKey.value].capabilities);
    });
    const unsendable = computed(
        () =>
            composerChannels.value.length === 0 ||
            channelEvaluations.value.some((item) => item.status.empty || item.status.over),
    );
    const disconnectedSelected = computed(() => disconnectedChannels(composerChannels.value, props.channels));
    const allSelectedConnected = computed(
        () => composerChannels.value.length > 0 && disconnectedSelected.value.length === 0,
    );
    const unqueueableSelected = computed(() =>
        unqueueableChannels(composerChannels.value, props.channels, selected.value?.id),
    );
    const allSelectedQueueable = computed(() => allSelectedConnected.value && unqueueableSelected.value.length === 0);
    const composerNextSlots = computed(() =>
        composerChannels.value.map((network) => ({
            network,
            slot: queueSlotAfter(
                props.channels[network].upcomingSlots,
                props.channels[network].heldSlots,
                selected.value?.id,
            ),
            scheduleEnabled:
                props.channels[network].schedule.enabled && props.channels[network].schedule.slots.length > 0,
        })),
    );
    const anySelectedWiremock = computed(
        () =>
            composerChannels.value.length > 0 &&
            composerChannels.value.every((network) => props.channels[network].deliveryTarget === 'wiremock'),
    );
    const composerChannelNames = computed(() =>
        composerChannels.value.map((network) => channelDisplayName(network)).join(' & '),
    );
    const composerDescription = computed(() => {
        if (selected.value?.state === 'mocked') {
            return t('social.composer.mocked');
        }
        const targets = composerChannels.value.map((net) => props.channels[net].deliveryTarget);
        if (targets.some((target) => target === null)) {
            return t('social.composer.incomplete');
        }
        if (targets.length > 0 && targets.every((target) => target === 'wiremock')) {
            return t('social.composer.testOnly');
        }
        if (targets.length > 0 && targets.every((target) => target === 'simulated')) {
            return t('social.composer.simulationOnly');
        }
        return t('social.composer.publicOn', { channels: composerChannelNames.value || networkName.value });
    });
    /** A post goes only through a connected profile; drafts-only channels have nothing to connect. */
    const selectableChannels = computed(() =>
        channelNetworks(props.channels).filter(
            (network) => props.channels[network].connected || props.channels[network].driver === 'disabled',
        ),
    );
    const connectableChannels = computed(() =>
        channelNetworks(props.channels).filter((network) => !selectableChannels.value.includes(network)),
    );
    /** Without a connected profile there is nowhere to send a new post. */
    const nothingToPostTo = computed(() => !selected.value && selectableChannels.value.length === 0);
    /** A post is sent through its author's own connection, so only the author sends it. */
    const canSend = computed(() => !selected.value || selected.value.can_publish);
    const editable = computed(
        () =>
            !selected.value ||
            (['draft', 'failed', 'cancelled', 'scheduled', 'mocked'].includes(selected.value.state) &&
                // Saving a waiting post takes it off the queue, which only who may cancel it can do.
                (selected.value.state !== 'scheduled' || selected.value.can_cancel)),
    );
    /** The composer can send only an editable post of the reader's own, through connected profiles. */
    const canDeliver = computed(() => editable.value && canSend.value && allSelectedConnected.value);
    const previewWhen = computed(() => (local.value ? `${local.value.replace('T', ' ')} · ${zone.value}` : undefined));
    const authorName = computed(() =>
        selected.value && !selected.value.mine ? selected.value.author : String(page.props.accountName ?? ''),
    );
    /** Images every selected channel accepts. */
    const maxMedia = computed(() =>
        Math.min(...composerChannels.value.map((network) => props.channels[network].capabilities.maxMedia ?? 1), 20),
    );
    const primaryLabel = computed(() => {
        const wiremock = anySelectedWiremock.value;
        if (scheduleMode.value === 'now')
            return wiremock ? t('social.composer.runTest') : t('social.composer.publishNow');
        if (scheduleMode.value === 'next')
            return wiremock ? t('social.composer.queueTest') : t('social.composer.addToQueue');
        return t('social.composer.scheduleAction');
    });
    const primaryDisabled = computed(
        () =>
            busy.value ||
            unsendable.value ||
            (scheduleMode.value === 'next' && !allSelectedQueueable.value) ||
            (scheduleMode.value === 'custom' && !local.value),
    );
    const scheduleHelp = computed(() => {
        if (scheduleMode.value === 'now')
            return t('social.composer.sendsNow', { channels: composerChannelNames.value });
        if (allSelectedQueueable.value)
            return t('social.composer.nextFreeSlot', {
                slots: composerNextSlots.value
                    .map((item) => {
                        const when = wallTime(item.slot!, zone.value).replace('T', ' ');
                        return composerNextSlots.value.length > 1
                            ? `${channelDisplayName(item.network)} ${when}`
                            : when;
                    })
                    .join(' · '),
            });
        if (composerNextSlots.value.some((item) => item.slot === undefined && item.scheduleEnabled))
            return t('social.composer.noFreeSlot');
        return t('social.composer.needsTimes');
    });

    function toggleChannel(network: PublishingChannelKey) {
        const isChecked = !selectedChannels.value.includes(network);
        const next = isChecked
            ? channelNetworks(props.channels).filter(
                  (item) => item === network || selectedChannels.value.includes(item),
              )
            : selectedChannels.value.filter((item) => item !== network);
        selectedChannels.value = next;
        if (!isChecked && activeCopyTab.value === network) {
            activeCopyTab.value = 'shared';
        }
    }

    function setChannelOverride(network: PublishingChannelKey, enabled: boolean) {
        if (enabled) {
            channelOverrides.value = {
                ...channelOverrides.value,
                [network]: channelOverrides.value[network] ?? body.value,
            };
        } else {
            const next = { ...channelOverrides.value };
            delete next[network];
            channelOverrides.value = next;
        }
    }

    function editor(entry?: PublishingPost, day?: string, hour?: number, minute = 0) {
        selected.value = entry;
        mediaIds.value = [...(entry?.media_ids ?? [])];
        requestKey = crypto.randomUUID();
        error.value = null;
        composerPanel.value = 'edit';
        activeCopyTab.value = 'shared';
        channelOverrides.value = {};
        const forNetwork = selectableChannels.value.filter((network) => network === props.network);
        selectedChannels.value = entry ? [entry.network] : forNetwork.length ? forNetwork : selectableChannels.value;
        body.value = entry?.body ?? '';
        local.value = entry?.due_at
            ? wallTime(entry.due_at, zone.value)
            : day
              ? `${day}T${String(hour ?? 9).padStart(2, '0')}:${String(minute).padStart(2, '0')}`
              : '';
        scheduleMode.value = entry?.due_at || day || !allSelectedQueueable.value ? 'custom' : 'next';
        open.value = true;
    }

    /** Opens a new post at a wall-clock time, or with no time when there is none. */
    function createAtLocalTime(value: string) {
        if (!value) {
            editor();
            return;
        }
        editor(undefined, value.slice(0, 10));
        local.value = value;
    }

    function publishNow() {
        if (anyChannelConfirmsPublish(composerChannels.value, props.channels)) confirmPublish.value = true;
        else void submit('publish');
    }

    function runPrimary() {
        if (scheduleMode.value === 'now') publishNow();
        else void submit(scheduleMode.value === 'next' ? 'queue' : 'schedule');
    }

    function connect(network: PublishingChannelKey) {
        if (busy.value) return;
        connectTarget = network;
        void submit('connect');
    }

    async function submit(action: string) {
        if (busy.value) return;
        const due = instant(local.value, zone.value);
        error.value = null;
        if (action === 'schedule' && (!due || due * 1000 <= Date.now())) {
            error.value = {
                message: t('social.page.futureTime'),
                recovery: 'none',
            };
            return;
        }
        if (action === 'disconnect' && !window.confirm(t('social.page.confirmDisconnect'))) return;
        if (action === 'delete' && !window.confirm(t('social.page.confirmDelete'))) return;
        busy.value = true;
        try {
            const isConnectionAction = ['connect', 'disconnect'].includes(action);
            let result: { next?: string; path?: string };
            if (isConnectionAction) {
                const targetNetwork = connectTarget ?? (props.network === 'threads' ? 'threads' : 'linkedin');
                connectTarget = undefined;
                const data: Record<string, string | number | null> = {
                    action,
                    zone: zone.value,
                    request_key: requestKey,
                    driver: props.driver,
                };
                result = await submitPublishingRequest(
                    (payload) => post(base.value + action + '?network=' + targetNetwork, payload, props.csrfToken),
                    data,
                    props.deliveryTarget,
                );
            } else if (selected.value) {
                const entryNetwork = selected.value.network;
                const channelMeta = props.channels[entryNetwork];
                const data: Record<string, string | number | string[] | null> = {
                    action,
                    body: body.value,
                    zone: zone.value,
                    request_key: requestKey,
                    driver: channelMeta.driver,
                    id: selected.value.id,
                    revision: selected.value.revision,
                    media_ids: mediaIds.value,
                };
                if (due) data.due = due;
                result = await submitPublishingRequest(
                    (payload) => post(base.value + 'posts?network=' + entryNetwork, payload, props.csrfToken),
                    data,
                    channelMeta.deliveryTarget,
                );
            } else {
                result = await post(
                    base.value + 'posts/batch',
                    {
                        action,
                        body: body.value,
                        zone: zone.value,
                        request_key: requestKey,
                        media_ids: mediaIds.value,
                        due: due ?? null,
                        channels: composerChannels.value.map((network) => ({
                            network,
                            body:
                                channelOverrides.value[network] !== undefined ? channelOverrides.value[network] : null,
                            driver: props.channels[network].driver,
                            expected_delivery_target: props.channels[network].deliveryTarget,
                        })),
                    },
                    props.csrfToken,
                );
            }
            if (result.next) {
                window.location.assign(result.next);
                return;
            }
            if (action === 'schedule') cursor.value = calendarDate(local.value.slice(0, 10));
            if (!isConnectionAction) open.value = false;
            if (action === 'idea') setView('ideas');
            else if (action === 'save') setView('drafts');
            else if (action === 'queue') setView('queue');
            else if (action === 'publish') setView('queue');
            else if (action === 'schedule') setView('week');
            else refresh();
        } catch (reason) {
            const batchDetail = reason instanceof RequestError ? formatBatchErrors(reason.body) : null;
            if (batchDetail) {
                error.value = { message: batchDetail, recovery: 'none' };
            } else {
                const mapped = formatRequestError(reason, legacyT, {
                    uncertainDelivery: ['publish', 'queue', 'schedule'].includes(action),
                    overrides: {
                        403: {
                            message: [
                                'Only its author can send this post, and only its author or an owner can cancel or delete it.',
                                'Solo su autor puede enviar esta publicación, y solo su autor o un propietario pueden cancelarla o eliminarla.',
                            ],
                            recovery: 'none',
                        },
                    },
                });
                error.value = { ...mapped, action };
            }
        } finally {
            busy.value = false;
        }
    }

    const composer = {
        open,
        busy,
        error,
        errorActionLabel,
        recoverFromError,
        selected,
        selectedChannels,
        composerChannels,
        selectableChannels,
        connectableChannels,
        nothingToPostTo,
        activeCopyTab,
        activeTabCustomized,
        activeCopyText,
        activeTextStatus,
        channelEvaluations,
        composerDescription,
        composerChannelNames,
        composerPanel,
        mediaIds,
        maxMedia,
        authorName,
        previewWhen,
        editable,
        canSend,
        canDeliver,
        unsendable,
        disconnectedSelected,
        scheduleMode,
        local,
        primaryLabel,
        primaryDisabled,
        scheduleHelp,
        confirmPublish,
        zone,
        toggleChannel,
        setChannelOverride,
        editor,
        createAtLocalTime,
        runPrimary,
        connect,
        submit,
    };
    provide(postComposerKey, composer);
    return composer;
}

/** The composer the publishing page owns, for the dialog parts it renders. */
export function usePostComposerContext(): PostComposer {
    const composer = inject(postComposerKey);
    if (!composer) throw new Error('usePostComposerContext() needs usePostComposer() in an ancestor.');
    return composer;
}
