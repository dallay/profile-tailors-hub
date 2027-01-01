import type { CalendarDate } from '@internationalized/date';
import { usePage } from '@inertiajs/vue3';
import { computed, inject, type InjectionKey, provide, ref, type Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { boundAccount } from '@/modules/social/domain/account-shares';
import { calendarDate } from '@/modules/social/domain/calendar';
import {
    defaultChannels,
    channelNetworks,
    anyChannelConfirmsPublish,
    canSaveComposer,
    canSendComposer,
    channelDisplayName,
    connectionTarget,
    createThreadItem,
    disconnectedChannels,
    evaluateChannels,
    formatBatchErrors,
    requiresThreadsReconnect,
    unqueueableChannels,
    type ChannelDraft,
    type ChannelMap,
    type DeliveryTarget,
    type PublishingCapability,
    type PublishingChannelKey,
    type PublishingNetworkFilter,
    type ScheduleMode,
    type ThreadDraftItem,
} from '@/modules/social/domain/composer';
import { submitPublishingRequest, type PublishingRequest } from '@/modules/social/domain/delivery-target';
import { isEditable, type PublishingPost } from '@/modules/social/domain/posts';
import { nextFreeSlot as queueSlotAfter } from '@/modules/social/domain/queue';
import { instant, wallTime } from '@/modules/social/domain/time';
import type { PublishingView } from '@/lib/application-navigation';
import { formatRequestError, type RequestErrorRecovery } from '@/lib/request-errors';
import { post, RequestError } from '@/lib/workspace-requests';

/** Writing one post for every channel, then giving each channel its own copy. */
export type ComposerStep = 'compose' | 'customize';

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
    const page = usePage<{ accountName?: string; features?: { ideas?: boolean } | null }>();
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
    const channelDrafts = ref<Partial<Record<PublishingChannelKey, ChannelDraft>>>({});
    const step = ref<ComposerStep>('compose');
    const composerPanel = ref<'edit' | 'preview'>('edit');
    const scheduleMode = ref<ScheduleMode>('custom');
    const confirmPublish = ref(false);
    /** A destructive action waiting for the reader to confirm it in a dialog. */
    const pendingConfirm = ref<'disconnect' | 'delete' | null>(null);
    /** Images still uploading. Their editor must stay open, or a finished upload has nowhere to go. */
    const uploads = ref(0);
    let requestKey = '';
    let connectTarget: PublishingChannelKey | undefined;
    let retryTarget: PublishingChannelKey | undefined;
    /** Set while an action is taken from beside a calendar entry: the composer stays shut and the page stays put. */
    let inPlace = false;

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
            if (action === 'connect' || action === 'disconnect') connectTarget = retryTarget;
            void submit(action, action === 'disconnect');
        }
    }

    const composerChannels = computed<PublishingChannelKey[]>(() =>
        selected.value ? [selected.value.network] : selectedChannels.value,
    );
    const channelCapabilities = computed(() =>
        Object.fromEntries(
            channelNetworks(props.channels).map((network) => [network, props.channels[network].capabilities]),
        ),
    );
    const channelEvaluations = computed(() =>
        evaluateChannels(
            composerChannels.value,
            { body: body.value, mediaIds: mediaIds.value },
            channelDrafts.value,
            channelCapabilities.value,
        ),
    );
    /** A new post for several channels is sent only once each channel has had its own look. */
    const multiChannel = computed(() => !selected.value && composerChannels.value.length > 1);
    /** Single-channel Threads mode shows the multi-post thread editor directly. */
    const singleChannelThreads = computed(
        () => composerChannels.value.length === 1 && composerChannels.value[0] === 'threads',
    );
    /** The shared post measured against the one channel it goes to; several channels measure it in their previews. */
    const sharedTextStatus = computed(() =>
        multiChannel.value || !channelEvaluations.value[0] ? null : channelEvaluations.value[0].status,
    );
    const unsavable = computed(() => !canSaveComposer(channelEvaluations.value, uploads.value));
    const unsendable = computed(() => !canSendComposer(channelEvaluations.value, uploads.value));
    const needsThreadsReconnect = computed(() => requiresThreadsReconnect(channelEvaluations.value, props.channels));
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
        if (targets.includes(null)) {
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
    const editable = computed(() => !selected.value || isEditable(selected.value));
    /** The composer can send only an editable post of the reader's own, through connected profiles. */
    const canDeliver = computed(() => editable.value && canSend.value && allSelectedConnected.value);
    const previewWhen = computed(() => (local.value ? `${local.value.replace('T', ' ')} · ${zone.value}` : undefined));
    const authorName = computed(() =>
        selected.value && !selected.value.mine ? selected.value.author : String(page.props.accountName ?? ''),
    );
    /** Images the shared post can hold: as many as the most generous channel takes; each channel then trims its own. */
    const maxMedia = computed(() =>
        Math.min(
            Math.max(1, ...composerChannels.value.map((network) => props.channels[network].capabilities.maxMedia ?? 1)),
            20,
        ),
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
            needsThreadsReconnect.value ||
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
        selectedChannels.value = isChecked
            ? channelNetworks(props.channels).filter(
                  (item) => item === network || selectedChannels.value.includes(item),
              )
            : selectedChannels.value.filter((item) => item !== network);
        if (isChecked) return;
        const { [network]: _dropped, ...rest } = channelDrafts.value;
        channelDrafts.value = rest;
        // With one channel left its own copy becomes the post itself, written in the single editor.
        const [only] = selectedChannels.value;
        if (selectedChannels.value.length === 1 && only) {
            const draft = channelDrafts.value[only];
            if (only === 'threads' && draft?.threadItems && draft.threadItems.length > 0) {
                body.value = draft.threadItems[0].body;
                mediaIds.value = [...draft.threadItems[0].mediaIds];
                channelDrafts.value = { threads: { threadItems: draft.threadItems } };
            } else {
                if (draft?.body !== undefined) body.value = draft.body;
                if (draft?.mediaIds !== undefined) mediaIds.value = [...draft.mediaIds];
                channelDrafts.value = {};
            }
            step.value = 'compose';
        }
        if (!selectedChannels.value.length) step.value = 'compose';
    }

    function setChannelBody(network: PublishingChannelKey, value: string) {
        channelDrafts.value = { ...channelDrafts.value, [network]: { ...channelDrafts.value[network], body: value } };
    }

    function setChannelMedia(network: PublishingChannelKey, ids: string[]) {
        channelDrafts.value = {
            ...channelDrafts.value,
            [network]: { ...channelDrafts.value[network], mediaIds: [...ids] },
        };
    }

    function setThreadsItems(items: ThreadDraftItem[]) {
        const next = items.length ? items : [createThreadItem('', [])];
        if (singleChannelThreads.value) {
            channelDrafts.value = {
                ...channelDrafts.value,
                threads: { ...channelDrafts.value.threads, threadItems: next },
            };
            body.value = next[0].body;
            mediaIds.value = [...next[0].mediaIds];
        } else {
            channelDrafts.value = {
                ...channelDrafts.value,
                threads: {
                    ...channelDrafts.value.threads,
                    body: next[0].body,
                    mediaIds: [...next[0].mediaIds],
                    threadItems: next,
                },
            };
        }
    }

    /** Drops a channel's own copy, so it follows the shared post again. */
    function resetChannel(network: PublishingChannelKey) {
        if (uploads.value) return;
        const { [network]: _dropped, ...rest } = channelDrafts.value;
        channelDrafts.value = rest;
    }

    function customize() {
        if (multiChannel.value && !uploads.value) step.value = 'customize';
    }

    function backToCompose() {
        if (!uploads.value) step.value = 'compose';
    }

    /** Loads `entry`, or an empty post, into the composer's fields without opening it. */
    function load(entry?: PublishingPost) {
        inPlace = false;
        selected.value = entry;
        mediaIds.value = [...(entry?.media_ids ?? [])];
        requestKey = crypto.randomUUID();
        error.value = null;
        composerPanel.value = 'edit';
        step.value = 'compose';
        channelDrafts.value = {};
        // Only a channel named in the address counts: without one the page shows LinkedIn by default.
        const chosen = new URL(page.url, 'http://localhost').searchParams.get('network');
        selectedChannels.value = entry ? [entry.network] : defaultChannels(selectableChannels.value, chosen);
        body.value = entry?.body ?? '';
        if (entry?.network === 'threads' && entry.thread_items && entry.thread_items.length > 0) {
            const hydrated = entry.thread_items.map((item) => createThreadItem(item.body, item.media_ids));
            channelDrafts.value = { threads: { threadItems: hydrated } };
            body.value = hydrated[0].body;
            mediaIds.value = [...hydrated[0].mediaIds];
        }
    }

    /** The composer's first time: the post's own, else the calendar slot that was clicked, else none. */
    function startTime(
        entry: PublishingPost | undefined,
        day: string | undefined,
        hour: number | undefined,
        minute: number,
    ) {
        if (entry?.due_at) return wallTime(entry.due_at, zone.value);
        if (!day) return '';
        return `${day}T${String(hour ?? 9).padStart(2, '0')}:${String(minute).padStart(2, '0')}`;
    }

    function editor(entry?: PublishingPost, day?: string, hour?: number, minute = 0) {
        load(entry);
        local.value = startTime(entry, day, hour, minute);
        scheduleMode.value = entry?.due_at || day || !allSelectedQueueable.value ? 'custom' : 'next';
        open.value = true;
    }

    /** Opens a new post with the text, images and channel of `entry`, and no time yet. */
    function duplicate(entry: PublishingPost) {
        editor();
        selectedChannels.value = [entry.network];
        body.value = entry.body;
        mediaIds.value = [...entry.media_ids];
        if (entry.network === 'threads' && entry.thread_items && entry.thread_items.length > 0) {
            const hydrated = entry.thread_items.map((item) => createThreadItem(item.body, item.media_ids));
            channelDrafts.value = { threads: { threadItems: hydrated } };
            body.value = hydrated[0].body;
            mediaIds.value = [...hydrated[0].mediaIds];
        }
    }

    /**
     * Takes `action` on a post from beside its calendar entry, without opening the composer. A new
     * time comes as a wall time in the reader's zone. Resolves true once the server took it; a
     * failure shows on the page, and a publish or delete that needs confirming asks first.
     */
    async function act(
        entry: PublishingPost,
        action: 'publish' | 'schedule' | 'save' | 'cancel' | 'delete',
        at?: string,
    ): Promise<boolean> {
        if (busy.value) return false;
        load(entry);
        inPlace = true;
        local.value = at ?? (entry.due_at ? wallTime(entry.due_at, zone.value) : '');
        if (action === 'publish' && anyChannelConfirmsPublish(composerChannels.value, props.channels)) {
            confirmPublish.value = true;
            return false;
        }
        return submit(action);
    }

    /** Opens a new post at a wall-clock time, or with no time when there is none. */
    function createAtLocalTime(value: string, network?: PublishingChannelKey) {
        if (!value) {
            editor();
            if (network) selectedChannels.value = [network];
            return;
        }
        editor(undefined, value.slice(0, 10));
        local.value = value;
        if (network) selectedChannels.value = [network];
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

    type SubmitResult = { next?: string; path?: string };

    async function sendConnection(action: string): Promise<SubmitResult> {
        const target = connectionTarget(props.network, props.channels, connectTarget);
        connectTarget = undefined;
        // A failed connection is retried for the network it was meant for.
        retryTarget = target.network;
        const data: Record<string, string | number | null> = {
            action,
            zone: zone.value,
            request_key: requestKey,
            driver: target.driver,
        };
        return submitPublishingRequest(
            (payload) => post(base.value + action + '?network=' + target.network, payload, props.csrfToken),
            data,
            target.deliveryTarget,
        );
    }

    function sendPost(action: string, entry: PublishingPost, due: number | null): Promise<SubmitResult> {
        const entryNetwork = entry.network;
        const channelMeta = props.channels[entryNetwork];
        const threadsItems = entryNetwork === 'threads' ? channelDrafts.value.threads?.threadItems : undefined;
        const rootBody = threadsItems?.[0]?.body ?? body.value;
        const rootMedia = threadsItems?.[0]?.mediaIds ?? mediaIds.value;
        const data: PublishingRequest = {
            action,
            body: rootBody,
            zone: zone.value,
            request_key: requestKey,
            driver: channelMeta.driver,
            id: entry.id,
            revision: entry.revision,
            media_ids: rootMedia,
            // A waiting post keeps its account; any other goes out through the channel's.
            account: boundAccount(entry) ?? channelMeta.account ?? null,
        };
        if (entryNetwork === 'threads' && threadsItems && threadsItems.length > 0) {
            data.thread_items = threadsItems.map((item) => ({ body: item.body, media_ids: item.mediaIds }));
        }
        if (due) data.due = due;
        return submitPublishingRequest(
            (payload) => post(base.value + 'posts?network=' + entryNetwork, payload, props.csrfToken),
            data,
            channelMeta.deliveryTarget,
        );
    }

    function sendBatch(action: string, due: number | null): Promise<SubmitResult> {
        return post(
            base.value + 'posts/batch',
            {
                action,
                body: body.value,
                zone: zone.value,
                request_key: requestKey,
                media_ids: mediaIds.value,
                due: due ?? null,
                channels: composerChannels.value.map((network) => {
                    const draft = channelDrafts.value[network];
                    const items = network === 'threads' ? draft?.threadItems : undefined;
                    return {
                        network,
                        body: items?.[0]?.body ?? draft?.body ?? null,
                        media_ids: items?.[0]?.mediaIds ?? draft?.mediaIds ?? null,
                        thread_items:
                            items && items.length > 1
                                ? items.map((item) => ({ body: item.body, media_ids: item.mediaIds }))
                                : null,
                        driver: props.channels[network].driver,
                        expected_delivery_target: props.channels[network].deliveryTarget,
                        account: props.channels[network].account ?? null,
                    };
                }),
            },
            props.csrfToken,
        );
    }

    /**
     * Ideas live in the content garden: the composer hands its text and images to the board and
     * opens it. The retry key follows the content, so a retry saves nothing twice while an edit
     * made after a lost answer is saved instead of being taken for the first request.
     */
    async function sendIdea(): Promise<SubmitResult> {
        const ideas = '/w/' + props.activeWorkspace.id + '/ideas';
        const key = `${requestKey}:${fingerprint(JSON.stringify([body.value, mediaIds.value]))}`;
        await post(ideas, { body: body.value, media_ids: mediaIds.value, request_key: key }, props.csrfToken);
        return { next: ideas };
    }

    function send(action: string, due: number | null): Promise<SubmitResult> {
        if (action === 'idea') return sendIdea();
        if (['connect', 'disconnect'].includes(action)) return sendConnection(action);
        if (selected.value) return sendPost(action, selected.value, due);
        return sendBatch(action, due);
    }

    /** The list a post lands in after each action, so the author sees it there. */
    const LANDING_VIEW: Partial<Record<string, PublishingView>> = {
        save: 'drafts',
        queue: 'queue',
        publish: 'queue',
        schedule: 'week',
    };

    function afterSent(action: string, besideEntry: boolean) {
        if (besideEntry) {
            refresh();
            return;
        }
        if (action === 'schedule') cursor.value = calendarDate(local.value.slice(0, 10));
        if (!['connect', 'disconnect'].includes(action)) open.value = false;
        const view = LANDING_VIEW[action];
        if (view) setView(view);
        else refresh();
    }

    function showError(reason: unknown, action: string) {
        const batchDetail = reason instanceof RequestError ? formatBatchErrors(reason.body) : null;
        if (batchDetail) {
            error.value = { message: batchDetail, recovery: 'none' };
        } else {
            const mapped = formatRequestError(reason, (key) => t(key), {
                uncertainDelivery: ['publish', 'queue', 'schedule'].includes(action),
                overrides: {
                    403: {
                        message: 'social.composer.errors.authorOnly',
                        recovery: 'none',
                    },
                },
            });
            error.value = { ...mapped, action };
        }
    }

    async function submit(action: string, confirmed = false): Promise<boolean> {
        if (busy.value) return false;
        if ((action === 'disconnect' || action === 'delete') && !confirmed) {
            pendingConfirm.value = action;
            return false;
        }
        const due = instant(local.value, zone.value);
        error.value = null;
        if (action === 'schedule' && (!due || due * 1000 <= Date.now())) {
            error.value = {
                message: t('social.page.futureTime'),
                recovery: 'none',
            };
            return false;
        }
        busy.value = true;
        // The composer may be opened while the request runs, so remember where it was sent from.
        const besideEntry = inPlace;
        const submittedKey = requestKey;
        try {
            const result = await send(action, due);
            // An idea saved from a composer that has since been reopened leaves the new one open.
            if (result.next && (action !== 'idea' || requestKey === submittedKey)) window.location.assign(result.next);
            else afterSent(action, besideEntry || requestKey !== submittedKey);
            return true;
        } catch (reason) {
            if (requestKey === submittedKey) showError(reason, action);
            else refresh();
            return false;
        } finally {
            busy.value = false;
        }
    }

    async function confirmPending() {
        const action = pendingConfirm.value;
        if (!action || busy.value) return;
        try {
            await submit(action, true);
        } finally {
            pendingConfirm.value = null;
        }
    }

    /** An idea holds one text, so it is offered only while no channel has text of its own. */
    const canSaveIdea = computed(
        () =>
            page.props.features?.ideas !== false &&
            !selected.value &&
            step.value === 'compose' &&
            !Object.keys(channelDrafts.value).length,
    );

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
        step,
        multiChannel,
        singleChannelThreads,
        sharedTextStatus,
        channelDrafts,
        channelEvaluations,
        needsThreadsReconnect,
        composerDescription,
        composerChannelNames,
        composerPanel,
        body,
        mediaIds,
        maxMedia,
        authorName,
        previewWhen,
        editable,
        canSend,
        canDeliver,
        canSaveIdea,
        unsavable,
        unsendable,
        disconnectedSelected,
        scheduleMode,
        local,
        primaryLabel,
        primaryDisabled,
        scheduleHelp,
        confirmPublish,
        pendingConfirm,
        confirmPending,
        uploads,
        zone,
        toggleChannel,
        setChannelBody,
        setChannelMedia,
        setThreadsItems,
        resetChannel,
        customize,
        backToCompose,
        editor,
        duplicate,
        act,
        createAtLocalTime,
        runPrimary,
        connect,
        submit,
    };
    provide(postComposerKey, composer);
    return composer;
}

/** The composer's count of images still uploading, when there is a composer to tell. */
export function useComposerUploads(): Ref<number> | undefined {
    return inject(postComposerKey, undefined)?.uploads;
}

/** The composer the publishing page owns, for the dialog parts it renders. */
export function usePostComposerContext(): PostComposer {
    const composer = inject(postComposerKey);
    if (!composer) throw new Error('usePostComposerContext() needs usePostComposer() in an ancestor.');
    return composer;
}

/** A short FNV-1a hash in hex: enough to tell two drafts apart in a retry key. */
function fingerprint(text: string): string {
    let hash = 0x811c9dc5;
    for (const char of text) hash = Math.imul(hash ^ (char.codePointAt(0) ?? 0), 0x01000193);
    return (hash >>> 0).toString(16).padStart(8, '0');
}
