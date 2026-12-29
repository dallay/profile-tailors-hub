<script lang="ts" setup>
import { Link } from '@inertiajs/vue3';
import { Plus } from '@lucide/vue';
import { computed } from 'vue';
import ActionEmptyState, { type EmptyStateAction } from '@/components/ActionEmptyState.vue';
import PublishingPostCard, { type PostCardEntry } from '@/features/social/components/PublishingPostCard.vue';
import { type Hold, queueDays } from '@/features/social/domain/queue';
import { wallTime } from '@/features/social/domain/time';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';

type QueueEntry = PostCardEntry & { network: 'linkedin' | 'threads'; due_at: number | null; media_ids: string[] };
const props = defineProps<{
    entries: QueueEntry[];
    slots: number[];
    /** Slots the server reports as taken, also by posts on other pages. */
    held?: Hold[];
    zone: string;
    mediaBase: string;
    scheduleEnabled: boolean;
    preferencesHref: string;
    stateLabel: (state: string) => string;
    errorLabel: (error: string) => string;
}>();
const emit = defineEmits<{ create: [local: string]; edit: [entryId: string] }>();

const days = computed(() => queueDays(props.entries, props.slots, props.zone, props.held));
const today = computed(() => wallTime(Date.now() / 1000, props.zone).slice(0, 10));
const locale = computed(() => t('en-US', 'es-ES'));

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
        ? [{ label: t('Create a post', 'Crear una publicación'), onClick: () => emit('create', '') }]
        : [{ label: t('Configure posting times', 'Configurar horarios'), href: props.preferencesHref }],
);
</script>
<template>
    <section
        :aria-label="t('Queue by day', 'Cola por día')"
        class="mx-auto flex w-full max-w-3xl min-w-0 flex-col gap-8"
    >
        <output v-if="!scheduleEnabled" class="block text-sm text-muted-foreground">
            {{
                t(
                    'Add to queue needs posting times. Open slots appear here once they are set in ',
                    'Añadir a la cola necesita horarios. Los huecos libres aparecen aquí cuando se configuran en ',
                )
            }}
            <Link :href="preferencesHref" class="font-medium text-foreground underline underline-offset-4"
                >{{ t('Preferences', 'Preferencias') }}
            </Link>
            .
        </output>
        <section v-for="group in days" :key="group.day" class="flex min-w-0 flex-col gap-4">
            <h2 class="text-base font-semibold">
                <template v-if="group.day === today"
                    >{{ t('Today', 'Hoy')
                    }}<span class="font-normal text-muted-foreground"
                        >, {{ shortDay(group.items[0].at) }}</span
                    ></template
                >
                <template v-else>{{ dayLabel(group.items[0].at) }}</template>
            </h2>
            <ol class="flex min-w-0 flex-col gap-3">
                <li
                    v-for="item in group.items"
                    :key="item.post?.id ?? `slot-${item.at}`"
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
                            t('New post for ', 'Nueva publicación para ') + `${dayLabel(item.at)}, ${time(item.at)}`
                        "
                        class="flex min-h-12 w-full items-center gap-2 rounded-xl border bg-card px-4 text-left text-sm font-medium text-muted-foreground shadow-xs transition-colors hover:border-ring/60 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                        type="button"
                        @click="emit('create', wallTime(item.at, zone))"
                    >
                        <Plus aria-hidden="true" class="size-4" />
                        {{ t('New', 'Nueva') }}
                    </button>
                </li>
            </ol>
        </section>
        <ActionEmptyState
            v-if="!days.length"
            :actions="emptyActions"
            :description="
                t('Posts waiting to publish will appear here.', 'Las publicaciones pendientes aparecerán aquí.')
            "
            :title="t('Nothing in the queue', 'La cola está vacía')"
            class="rounded-xl border border-dashed"
            title-as="h2"
        />
    </section>
</template>
