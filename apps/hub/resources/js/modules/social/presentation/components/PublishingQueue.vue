<script lang="ts" setup>
import { Link } from '@inertiajs/vue3';
import { Plus } from '@lucide/vue';
import { computed } from 'vue';
import { I18nT, useI18n } from 'vue-i18n';
import ActionEmptyState, { type EmptyStateAction } from '@/components/ActionEmptyState.vue';
import PublishingPostCard, {
    type PostCardEntry,
} from '@/modules/social/presentation/components/PublishingPostCard.vue';
import { channelDisplayName, type PublishingChannelKey } from '@/modules/social/domain/composer';
import { type ChannelSlots, type Hold, queueDays } from '@/modules/social/domain/queue';
import { wallTime } from '@/modules/social/domain/time';
import { cn } from '@/lib/utils';

type QueueEntry = PostCardEntry & { network: PublishingChannelKey; due_at: number | null; media_ids: string[] };
const props = defineProps<{
    entries: QueueEntry[];
    slots: number[] | ChannelSlots<PublishingChannelKey>[];
    /** Slots the server reports as taken, also by posts on other pages. */
    held?: Hold[];
    zone: string;
    mediaBase: string;
    scheduleEnabled: boolean;
    preferencesHref: string;
    stateLabel: (state: string) => string;
    errorLabel: (error: string) => string;
}>();
const emit = defineEmits<{ create: [local: string, network?: PublishingChannelKey]; edit: [entryId: string] }>();
const { t, locale } = useI18n();

const days = computed(() => queueDays(props.entries, props.slots, props.zone, props.held));
const today = computed(() => wallTime(Date.now() / 1000, props.zone).slice(0, 10));

function dayLabel(at: number) {
    return new Intl.DateTimeFormat(locale.value, {
        timeZone: props.zone,
        weekday: 'long',
        month: 'long',
        day: 'numeric',
    }).format(at * 1000);
}

function shortDay(at: number) {
    return new Intl.DateTimeFormat(locale.value, { timeZone: props.zone, month: 'long', day: 'numeric' }).format(
        at * 1000,
    );
}

function time(at: number) {
    return new Intl.DateTimeFormat(locale.value, { timeZone: props.zone, hour: 'numeric', minute: '2-digit' }).format(
        at * 1000,
    );
}

const emptyActions = computed<EmptyStateAction[]>(() =>
    props.scheduleEnabled
        ? [{ label: t('social.queue.createPost'), onClick: () => emit('create', '') }]
        : [{ label: t('social.queue.configureTimes'), href: props.preferencesHref }],
);
</script>
<template>
    <section :aria-label="t('social.queue.region')" class="mx-auto flex w-full max-w-3xl min-w-0 flex-col gap-8">
        <output v-if="!scheduleEnabled" class="block text-sm text-muted-foreground">
            <I18nT keypath="social.queue.needsTimes" scope="global">
                <template #preferences>
                    <Link :href="preferencesHref" class="font-medium text-foreground underline underline-offset-4">{{
                        t('social.queue.preferences')
                    }}</Link>
                </template>
            </I18nT>
        </output>
        <section v-for="group in days" :key="group.day" class="flex min-w-0 flex-col gap-4">
            <h2 class="text-base font-semibold">
                <template v-if="group.day === today"
                    >{{ t('social.queue.today')
                    }}<span class="font-normal text-muted-foreground"
                        >, {{ shortDay(group.items[0].at) }}</span
                    ></template
                >
                <template v-else>{{ dayLabel(group.items[0].at) }}</template>
            </h2>
            <ol class="flex min-w-0 flex-col gap-3">
                <li
                    v-for="item in group.items"
                    :key="item.post?.id ?? `slot-${item.network ?? 'default'}-${item.at}`"
                    class="grid min-w-0 gap-2 sm:grid-cols-[6rem_minmax(0,1fr)] sm:gap-4"
                >
                    <span
                        :class="cn('sm:self-center', item.post && 'sm:self-start sm:pt-4')"
                        class="text-sm font-medium tabular-nums"
                        >{{ time(item.at) }}</span
                    >
                    <PublishingPostCard
                        v-if="item.post"
                        :entry="item.post"
                        :error-label="errorLabel"
                        :images="item.post.media_ids.map((id) => mediaBase + '/' + id)"
                        :network="item.post.network"
                        :state-label="stateLabel"
                        @edit="emit('edit', $event)"
                    />
                    <button
                        v-else
                        :aria-label="
                            item.network
                                ? t('social.queue.newChannelPostFor', {
                                      network: channelDisplayName(item.network),
                                      day: dayLabel(item.at),
                                      time: time(item.at),
                                  })
                                : t('social.queue.newPostFor', { day: dayLabel(item.at), time: time(item.at) })
                        "
                        class="flex min-h-12 w-full items-center gap-2 rounded-xl border bg-card px-4 text-left text-sm font-medium text-muted-foreground shadow-xs transition-colors hover:border-ring/60 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                        type="button"
                        @click="emit('create', wallTime(item.at, zone), item.network)"
                    >
                        <Plus aria-hidden="true" class="size-4" />
                        {{
                            item.network
                                ? t('social.queue.newForChannel', { network: channelDisplayName(item.network) })
                                : t('social.queue.new')
                        }}
                    </button>
                </li>
            </ol>
        </section>
        <ActionEmptyState
            v-if="!days.length"
            :actions="emptyActions"
            :description="t('social.queue.emptyDescription')"
            :title="t('social.queue.emptyTitle')"
            class="rounded-xl border border-dashed"
            title-as="h2"
        />
    </section>
</template>
