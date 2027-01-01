<script lang="ts" setup>
import type { CalendarDate } from '@internationalized/date';
import { Plus } from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionAlert from '@/components/ActionAlert.vue';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import AccountSharing from '@/modules/social/presentation/components/AccountSharing.vue';
import CalendarNotices from '@/modules/social/presentation/components/CalendarNotices.vue';
import ChannelsSettings from '@/modules/social/presentation/components/ChannelsSettings.vue';
import CalendarPeriodNav from '@/modules/social/presentation/components/CalendarPeriodNav.vue';
import type { CalendarPostAction } from '@/modules/social/presentation/components/CalendarPostActions.vue';
import CalendarPostDialog from '@/modules/social/presentation/components/CalendarPostDialog.vue';
import CalendarPostPopover from '@/modules/social/presentation/components/CalendarPostPopover.vue';
import InsightsPanel from '@/modules/social/presentation/components/InsightsPanel.vue';
import MediaLibrary from '@/modules/social/presentation/components/MediaLibrary.vue';
import MonthCalendar from '@/modules/social/presentation/components/MonthCalendar.vue';
import PostComposerDialog from '@/modules/social/presentation/components/PostComposerDialog.vue';
import PostListPanel from '@/modules/social/presentation/components/PostListPanel.vue';
import PostListTabs from '@/modules/social/presentation/components/PostListTabs.vue';
import PostPager from '@/modules/social/presentation/components/PostPager.vue';
import PublishConfirmDialog from '@/modules/social/presentation/components/PublishConfirmDialog.vue';
import PublishingFilters from '@/modules/social/presentation/components/PublishingFilters.vue';
import PublishingHeader from '@/modules/social/presentation/components/PublishingHeader.vue';
import PublishingPreferences from '@/modules/social/presentation/components/PublishingPreferences.vue';
import PublishingQueue from '@/modules/social/presentation/components/PublishingQueue.vue';
import PublishingWeekCalendar from '@/modules/social/presentation/components/PublishingWeekCalendar.vue';
import ReportsPanel from '@/modules/social/presentation/components/ReportsPanel.vue';
import WorkspaceSharing from '@/modules/social/presentation/components/WorkspaceSharing.vue';
import { useCalendarPeriod } from '@/modules/social/application/useCalendarPeriod';
import { useCalendarPosts } from '@/modules/social/application/useCalendarPosts';
import { useMediaLibrary } from '@/modules/social/application/useMediaLibrary';
import { usePostComposer } from '@/modules/social/application/usePostComposer';
import { usePostLabels } from '@/modules/social/application/usePostLabels';
import { usePostPaging } from '@/modules/social/application/usePostPaging';
import { usePublishingNavigation } from '@/modules/social/application/usePublishingNavigation';
import { usePublishingView } from '@/modules/social/application/usePublishingView';
import { useTimeZone } from '@/modules/social/application/useTimeZone';
import type { ChannelAccount, ShareRequest } from '@/modules/social/domain/account-shares';
import { TIMELINE_HOURS } from '@/modules/social/domain/calendar';
import { openSlotMinute } from '@/modules/social/domain/time';
import {
    channelDisplayName,
    channelNetworks,
    connectableNetworks,
    connectedNetworks,
    hasActiveSchedule,
    type ChannelMap,
    type DeliveryTarget,
    type PublishingCapability,
    type PublishingChannelKey,
    type PublishingNetworkFilter,
} from '@/modules/social/domain/composer';
import { postList, type PostCounts } from '@/modules/social/domain/lists';
import { isEditable, type PublishingPost } from '@/modules/social/domain/posts';
import type { ChannelSlots, Hold } from '@/modules/social/domain/queue';
import type { TransferOverview } from '@/modules/social/domain/transfers';
import WorkspaceShell from '@/pages/Workspaces/WorkspaceShell.vue';
import SegmentedControl from '@/shared/components/SegmentedControl.vue';

const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    /** One window of posts: a page of the current list, or the calendar's visible days. */
    posts: PublishingPost[];
    nextCursor: string | null;
    prevCursor: string | null;
    postCounts: PostCounts;
    calendar: { days: { day: string; total: number }[]; undated: number } | null;
    heldSlots: Hold[];
    transfers: TransferOverview;
    accounts: ChannelAccount[];
    accountShares: ShareRequest[];
    network: PublishingNetworkFilter;
    channels: ChannelMap;
    csrfToken: string;
    connected: boolean;
    driver: string;
    deliveryTarget: DeliveryTarget;
    schedule: { enabled: boolean; timeZone: string; slots: { weekday: number; localTime: string }[] };
    upcomingSlots: number[];
    capabilities: PublishingCapability;
    /** Whether the server can search Unsplash. */
    unsplash?: boolean;
}>();

const { t } = useI18n();
const { stateLabel, errorText } = usePostLabels();
const { view, listView, networkName, pageTitle, isCalendar, showListTabs, showCalendarModes, isPaged } =
    usePublishingView(() => props.network);
const { zone, zones } = useTimeZone();
const { cursor, dates, periodLabel, loading, tick, move, goToday, isPastDay, isToday, isInCurrentMonth } =
    useCalendarPeriod(view, zone);
const { setView, setNetwork, refresh } = usePublishingNavigation({
    workspaceId: () => props.activeWorkspace.id,
    network: () => props.network,
    view,
    cursor,
    zone,
});
const { hasVisibleEntries, partialDays, undatedTotal, previewOf } = useCalendarPosts(
    () => props.posts,
    () => props.calendar,
    dates,
    zone,
);
const { paging, listTotal, nextPage, previousPage } = usePostPaging(props, listView);
const { mediaBase, mediaRefresh, invalidateMedia } = useMediaLibrary(() => props.activeWorkspace.id);
const {
    open,
    busy,
    error,
    errorActionLabel,
    recoverFromError,
    editor,
    duplicate,
    act,
    createAtLocalTime,
    submit,
    connect,
    selected,
    pendingConfirm,
    confirmPending,
} = usePostComposer(props, { zone, cursor, networkName, setView, refresh });
const pendingConfirmDialog = computed(() => {
    if (pendingConfirm.value === 'disconnect') {
        return {
            title: t('social.page.confirmDisconnect'),
            description: t('common.confirm.publishing.disconnectDescription'),
            confirmLabel: t('common.confirm.publishing.disconnectConfirm'),
        };
    }
    if (pendingConfirm.value === 'delete') {
        return {
            title: t('social.page.confirmDelete'),
            description: t('common.confirm.publishing.deleteDraftDescription'),
            confirmLabel: t('common.confirm.publishing.deleteConfirm'),
        };
    }
    return null;
});

const entries = computed(() => postList(props.posts, listView.value));
const availableChannels = computed(() => channelNetworks(props.channels));
const preferencesNetwork = ref<PublishingChannelKey>(
    props.network !== 'all' && availableChannels.value.includes(props.network)
        ? props.network
        : (availableChannels.value[0] ?? 'linkedin'),
);
watch(
    () => props.network,
    (next) => {
        if (next !== 'all' && availableChannels.value.includes(next)) {
            preferencesNetwork.value = next;
        }
    },
);
const preferencesChannelOptions = computed(() =>
    availableChannels.value.map((network) => ({
        value: network,
        label: channelDisplayName(network),
    })),
);
const owner = computed(() => props.activeWorkspace.role === 'owner');
const connectedChannels = computed(() => connectedNetworks(props.channels));
/** With no channel to post to the calendar has nowhere to plan a post; drafts-only channels take drafts. */
const calendarLocked = computed(
    () =>
        connectedChannels.value.length === 0 &&
        !availableChannels.value.some((network) => props.channels[network].driver === 'disabled'),
);
const unconnectedChannels = computed(() => connectableNetworks(props.channels));
const listConnectable = computed<PublishingChannelKey[]>(() => {
    if (props.network === 'all') return unconnectedChannels.value;
    const channel = props.channels[props.network];
    return channel && !channel.connected && channel.driver !== 'disabled' ? [props.network] : [];
});
const queueScheduleEnabled = computed(() =>
    props.network === 'all'
        ? hasActiveSchedule(props.channels, 'all')
        : props.schedule.enabled && props.schedule.slots.length > 0,
);
const queueSlots = computed<number[] | ChannelSlots<PublishingChannelKey>[]>(() => {
    if (props.prevCursor) return [];
    if (props.network === 'all') {
        return availableChannels.value.map((network) => ({
            network,
            slots: props.channels[network].upcomingSlots,
            held: props.channels[network].heldSlots,
        }));
    }
    return props.upcomingSlots;
});
const queuePreferencesHref = computed(() =>
    props.network === 'all'
        ? `/w/${props.activeWorkspace.id}/publishing?view=preferences`
        : `/w/${props.activeWorkspace.id}/publishing?view=preferences&network=${props.network}`,
);

function isClosedDay(day: CalendarDate) {
    return calendarLocked.value || isPastDay(day);
}

/**
 * A calendar entry opens beside itself, read-only once it went out; elsewhere editable posts open
 * in the composer and non-editable posts open in the read-only details dialog.
 */
const viewing = shallowRef<{ post: PublishingPost; anchor: HTMLElement }>();
const detailed = shallowRef<PublishingPost>();
/** The page refreshes while posts go out, so an open post follows its latest state. */
const current = (post?: PublishingPost) => (post && props.posts.find((item) => item.id === post.id)) || post;
const viewingPost = computed(() => current(viewing.value?.post) ?? null);
const detailedPost = computed(() => current(detailed.value) ?? null);

function openPost(entry: PublishingPost, anchor?: HTMLElement) {
    if (anchor) viewing.value = { post: entry, anchor };
    else if (isEditable(entry)) editor(entry);
    else openDetails(entry);
}

function editEntry(id: string, anchor?: HTMLElement) {
    const entry = props.posts.find((item) => item.id === id);
    if (entry) openPost(entry, anchor);
}

function openDetails(post: PublishingPost) {
    viewing.value = undefined;
    detailed.value = post;
}

function closePost() {
    viewing.value = undefined;
    detailed.value = undefined;
}

function runPostAction(post: PublishingPost, action: CalendarPostAction) {
    closePost();
    if (action === 'edit') editor(post);
    else if (action === 'duplicate') duplicate(post);
    else if (action === 'moveToDrafts') void act(post, 'save');
    else void act(post, action);
}

// The picker supplies its original post so a newer revision conflicts on save.
function reschedulePost(post: PublishingPost, local: string) {
    closePost();
    void act(post, 'schedule', local);
}

/** A day opens the composer at its first time still open: 09:00 on a later day, the next free quarter hour today. */
function createOnDay(day: CalendarDate) {
    tick();
    if (isClosedDay(day)) return;
    const key = day.toString();
    const hours = isToday(day) ? TIMELINE_HOURS : [9];
    for (const hour of hours) {
        const minute = openSlotMinute(key, hour, zone.value, Date.now());
        if (minute !== null) return editor(undefined, key, hour, minute);
    }
    editor(undefined, key);
}

function showWeekOf(day: CalendarDate) {
    setView('week', day);
}

let timer: ReturnType<typeof setInterval>;
onMounted(() => {
    timer = setInterval(() => {
        tick();
        if (!open.value && !document.hidden && props.postCounts.queue > 0) refresh();
    }, 15000);
});
onUnmounted(() => clearInterval(timer));
</script>
<template>
    <WorkspaceShell :title="pageTitle">
        <template #toolbar>
            <Button size="sm" @click="editor()">
                <Plus />
                {{ t('social.page.newPost') }}
            </Button>
        </template>
        <PublishingHeader
            :busy="busy"
            :channels="channels"
            :connected="connected"
            :driver="driver"
            :network="network"
            :network-name="networkName"
            :title="pageTitle"
            :workspace-name="activeWorkspace.name"
            @connect="connect"
            @disconnect="submit('disconnect')"
        />
        <ActionAlert
            v-if="error && !open"
            :message="error.message"
            :action-label="errorActionLabel"
            :action-disabled="busy"
            @action="recoverFromError"
        />
        <div
            v-if="view !== 'media' && view !== 'preferences' && view !== 'channels'"
            class="flex flex-wrap items-end justify-between gap-x-4 gap-y-3 border-b"
        >
            <PostListTabs
                v-if="showListTabs"
                :counts="postCounts"
                :network="network"
                :view="view"
                :workspace-id="activeWorkspace.id"
            />
            <CalendarPeriodNav v-else-if="isCalendar" :period-label="periodLabel" @move="move" @today="goToday" />
            <PublishingFilters
                v-model:zone="zone"
                :network="network"
                :networks="connectedChannels"
                :show-calendar-modes="showCalendarModes"
                :view="view"
                :zones="zones"
                @network="setNetwork"
                @view="setView"
            />
        </div>
        <MediaLibrary
            v-if="view === 'media'"
            :csrf="csrfToken"
            :invalidate="invalidateMedia"
            :path="mediaBase"
            :refresh="mediaRefresh"
        />
        <ChannelsSettings
            v-else-if="view === 'channels'"
            :accounts="accounts"
            :channels="channels"
            :csrf="csrfToken"
            :workspace-id="activeWorkspace.id"
        />
        <div v-else-if="view === 'preferences'" class="max-w-5xl">
            <div v-if="preferencesChannelOptions.length" class="mb-6">
                <SegmentedControl
                    :label="t('social.preferences.channel')"
                    :model-value="preferencesNetwork"
                    :options="preferencesChannelOptions"
                    class="inline-flex rounded-lg border bg-background p-0.5"
                    @update:model-value="preferencesNetwork = $event"
                />
            </div>
            <PublishingPreferences
                :key="JSON.stringify([activeWorkspace.id, preferencesNetwork, channels[preferencesNetwork].account])"
                :account="channels[preferencesNetwork].account"
                :editable="channels[preferencesNetwork].scheduleEditable"
                :schedule="channels[preferencesNetwork].schedule"
                :workspace-id="activeWorkspace.id"
                :network="preferencesNetwork"
            />
            <AccountSharing
                :accounts="accounts"
                :csrf="csrfToken"
                :owner="owner"
                :requests="accountShares"
                :workspace-id="activeWorkspace.id"
            />
            <WorkspaceSharing
                :csrf="csrfToken"
                :owner="owner"
                :transfers="transfers"
                :workspace-id="activeWorkspace.id"
            />
        </div>
        <InsightsPanel v-else-if="view === 'insights'" :counts="postCounts" :network-name="networkName" />
        <ReportsPanel v-else-if="view === 'reports'" :counts="postCounts" :network-name="networkName" />
        <section v-else-if="isCalendar" class="min-w-0">
            <div :aria-busy="loading" class="min-w-0">
                <CalendarNotices
                    :connectable="unconnectedChannels"
                    :empty="!hasVisibleEntries"
                    :loading="loading"
                    :locked="calendarLocked"
                    :partial-days="view === 'week' ? partialDays : []"
                    :undated="undatedTotal"
                    @connect="connect"
                    @open-all="setView('list')"
                    @open-drafts="setView('drafts')"
                />
                <PublishingWeekCalendar
                    v-if="view === 'week'"
                    :dates="dates"
                    :entries="entries"
                    :locked="calendarLocked"
                    :network-name="networkName"
                    :state-label="stateLabel"
                    :zone="zone"
                    @create="(day, hour, minute) => editor(undefined, day, hour, minute)"
                    @edit="editEntry"
                />
                <MonthCalendar
                    v-else
                    :dates="dates"
                    :is-in-current-month="isInCurrentMonth"
                    :is-past-day="isClosedDay"
                    :is-today="isToday"
                    :preview-of="previewOf"
                    :show-network="network === 'all'"
                    :zone="zone"
                    @create="createOnDay"
                    @edit="openPost"
                    @show-week="showWeekOf"
                />
            </div>
        </section>
        <PublishingQueue
            v-else-if="view === 'queue'"
            :entries="entries"
            :error-label="errorText"
            :held="network === 'all' ? [] : heldSlots"
            :media-base="mediaBase"
            :preferences-href="queuePreferencesHref"
            :schedule-enabled="queueScheduleEnabled"
            :slots="queueSlots"
            :state-label="stateLabel"
            :zone="zone"
            @create="createAtLocalTime"
            @edit="editEntry"
        />
        <PostListPanel
            v-else
            :busy="busy"
            :connectable="listConnectable"
            :connected="connected"
            :entries="entries"
            :media-base="mediaBase"
            :view="view"
            :zone="zone"
            @connect="connect"
            @create="editor()"
            @edit="editEntry"
        />
        <PostPager
            v-if="isPaged && (prevCursor || nextCursor)"
            :disabled="busy || paging"
            :next-cursor="nextCursor"
            :prev-cursor="prevCursor"
            :shown="posts.length"
            :total="listTotal"
            @next="nextPage"
            @previous="previousPage"
        />
        <PostComposerDialog
            :accounts="accounts"
            :csrf="csrfToken"
            :invalidate-media="invalidateMedia"
            :media-base="mediaBase"
            :unsplash="unsplash ? `/w/${activeWorkspace.id}/unsplash-photos` : undefined"
        />
        <CalendarPostPopover
            :accounts="accounts"
            :anchor="viewing?.anchor ?? null"
            :busy="busy"
            :media-base="mediaBase"
            :post="viewingPost"
            :zone="zone"
            @action="runPostAction"
            @close="viewing = undefined"
            @details="openDetails"
            @reschedule="reschedulePost"
        />
        <CalendarPostDialog
            :accounts="accounts"
            :busy="busy"
            :media-base="mediaBase"
            :post="detailedPost"
            :zone="zone"
            @action="runPostAction"
            @close="detailed = undefined"
            @reschedule="reschedulePost"
        />
        <PublishConfirmDialog />
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="pendingConfirmDialog?.confirmLabel"
            :description="pendingConfirmDialog?.description"
            :open="Boolean(pendingConfirm)"
            :title="pendingConfirmDialog?.title ?? ''"
            confirm-variant="destructive"
            @cancel="pendingConfirm = null"
            @confirm="confirmPending"
            @update:open="(value) => !value && (pendingConfirm = null)"
        />
    </WorkspaceShell>
</template>
