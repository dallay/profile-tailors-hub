<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import PublishingPostCard, {
    type PostCardEntry,
} from '@/modules/social/presentation/components/PublishingPostCard.vue';
import { wallTime } from '@/modules/social/domain/time';

type TimelineEntry = PostCardEntry & { network: 'linkedin' | 'threads'; due_at: number | null; media_ids: string[] };

const props = defineProps<{
    entries: TimelineEntry[];
    zone: string;
    mediaBase: string;
    stateLabel: (state: string) => string;
    errorLabel: (error: string) => string;
}>();
const emit = defineEmits<{ edit: [entryId: string] }>();

const { t, locale } = useI18n();
const today = computed(() => wallTime(Date.now() / 1000, props.zone).slice(0, 10));
const tomorrow = computed(() => wallTime(Date.now() / 1000 + 86_400, props.zone).slice(0, 10));

// Posts keep the server's order inside a day; undated drafts gather under one heading.
const groups = computed(() => {
    const byDay = new Map<string, TimelineEntry[]>();
    for (const entry of props.entries) {
        const day = entry.due_at ? wallTime(entry.due_at, props.zone).slice(0, 10) : '';
        byDay.set(day, [...(byDay.get(day) ?? []), entry]);
    }
    return [...byDay.entries()].map(([day, items]) => ({ day, items }));
});

function heading(day: string, at: number | null) {
    if (!day || !at) return { lead: t('social.post.timeline.unscheduled'), rest: '' };
    const date = new Intl.DateTimeFormat(locale.value, { timeZone: props.zone, month: 'long', day: 'numeric' }).format(
        at * 1000,
    );
    if (day === today.value) return { lead: t('social.post.timeline.today'), rest: date };
    if (day === tomorrow.value) return { lead: t('social.post.timeline.tomorrow'), rest: date };
    const weekday = new Intl.DateTimeFormat(locale.value, { timeZone: props.zone, weekday: 'long' }).format(at * 1000);
    return { lead: weekday.charAt(0).toUpperCase() + weekday.slice(1), rest: date };
}

function time(at: number) {
    return new Intl.DateTimeFormat(locale.value, { timeZone: props.zone, hour: 'numeric', minute: '2-digit' }).format(
        at * 1000,
    );
}
</script>

<template>
    <div class="mx-auto flex w-full max-w-3xl min-w-0 flex-col gap-8">
        <section v-for="group in groups" :key="group.day || 'undated'" class="flex min-w-0 flex-col gap-4">
            <h2 class="text-base font-semibold">
                {{ heading(group.day, group.items[0].due_at).lead
                }}<span v-if="heading(group.day, group.items[0].due_at).rest" class="font-normal text-muted-foreground"
                    >, {{ heading(group.day, group.items[0].due_at).rest }}</span
                >
            </h2>
            <ol class="flex min-w-0 flex-col gap-4">
                <li
                    v-for="entry in group.items"
                    :key="entry.id"
                    class="grid min-w-0 gap-2 sm:grid-cols-[6rem_minmax(0,1fr)] sm:gap-4"
                >
                    <div class="flex items-center gap-2 sm:flex-col sm:items-start sm:pt-4">
                        <span class="text-sm font-medium tabular-nums">{{
                            entry.due_at ? time(entry.due_at) : t('social.post.timeline.noTime')
                        }}</span>
                        <Badge v-if="!entry.due_at && entry.state === 'draft'" variant="secondary">{{
                            t('social.post.timeline.draft')
                        }}</Badge>
                    </div>
                    <PublishingPostCard
                        :entry="entry"
                        :error-label="errorLabel"
                        :images="entry.media_ids.map((id) => mediaBase + '/' + id)"
                        :network="entry.network"
                        :state-label="stateLabel"
                        @edit="emit('edit', $event)"
                    />
                </li>
            </ol>
        </section>
    </div>
</template>
