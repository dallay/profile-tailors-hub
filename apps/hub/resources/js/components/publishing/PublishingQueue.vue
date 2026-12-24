<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { Clock3, Plus, Send } from '@lucide/vue';
import { computed } from 'vue';
import { Badge } from '@/components/ui/badge';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { queueDays } from '@/lib/publishing-queue';
import { wallTime } from '@/lib/publishing-time';
import { t } from '@/lib/locale';

type QueueEntry = {
    id: string;
    body: string;
    state: string;
    due_at: number | null;
    error: string | null;
    mine: boolean;
};
const props = defineProps<{
    entries: QueueEntry[];
    slots: number[];
    zone: string;
    scheduleEnabled: boolean;
    preferencesHref: string;
    stateLabel: (state: string) => string;
    errorLabel: (error: string) => string;
}>();
const emit = defineEmits<{ create: [local: string]; edit: [entryId: string] }>();

const days = computed(() => queueDays(props.entries, props.slots, props.zone));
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
function time(at: number) {
    return wallTime(at, props.zone).slice(11);
}
</script>
<template>
    <section class="grid min-w-0 gap-6" :aria-label="t('Queue by day', 'Cola por día')">
        <p v-if="!scheduleEnabled" role="status" class="text-sm text-muted-foreground">
            {{
                t(
                    'Add to queue needs posting times. Open slots appear here once they are set in ',
                    'Añadir a la cola necesita horarios. Los huecos libres aparecen aquí cuando se configuran en ',
                )
            }}<Link :href="preferencesHref" class="font-medium text-foreground underline underline-offset-4">{{
                t('Preferences', 'Preferencias')
            }}</Link
            >.
        </p>
        <section v-for="group in days" :key="group.day" class="grid min-w-0 gap-2">
            <h2 class="text-sm font-semibold">
                {{ group.day === today ? t('Today', 'Hoy') + ' · ' : '' }}{{ dayLabel(group.items[0].at) }}
            </h2>
            <ol class="grid min-w-0 gap-2">
                <li v-for="item in group.items" :key="item.post?.id ?? `slot-${item.at}`" class="min-w-0">
                    <button
                        v-if="item.post"
                        type="button"
                        class="flex w-full min-w-0 items-start gap-3 rounded-lg border p-3 text-left hover:bg-muted/50 focus-visible:outline-2 focus-visible:outline-ring"
                        @click="emit('edit', item.post.id)"
                    >
                        <span class="w-12 shrink-0 pt-0.5 text-sm font-medium tabular-nums">{{ time(item.at) }}</span>
                        <span class="min-w-0 flex-1">
                            <span class="line-clamp-3 text-sm break-words">{{ item.post.body }}</span>
                            <span v-if="item.post.error" class="mt-1 block text-xs text-muted-foreground">{{
                                errorLabel(item.post.error)
                            }}</span>
                        </span>
                        <Badge variant="secondary" class="shrink-0">
                            <Clock3 v-if="item.post.state === 'scheduled'" aria-hidden="true" />
                            <Send v-else aria-hidden="true" />
                            {{ stateLabel(item.post.state) }}
                        </Badge>
                    </button>
                    <button
                        v-else
                        type="button"
                        class="flex min-h-11 w-full items-center gap-3 rounded-lg border border-dashed p-3 text-left text-sm text-muted-foreground hover:bg-muted/50 hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring"
                        :aria-label="
                            t('New post for ', 'Nueva publicación para ') + `${dayLabel(item.at)}, ${time(item.at)}`
                        "
                        @click="emit('create', wallTime(item.at, zone))"
                    >
                        <span class="w-12 shrink-0 font-medium tabular-nums">{{ time(item.at) }}</span>
                        <Plus class="size-4" aria-hidden="true" />
                        {{ t('Open slot · New post', 'Hueco libre · Nueva publicación') }}
                    </button>
                </li>
            </ol>
        </section>
        <Empty v-if="!days.length" class="rounded-xl border">
            <EmptyHeader>
                <EmptyTitle as="h2">{{ t('Nothing in the queue', 'La cola está vacía') }}</EmptyTitle>
                <EmptyDescription>{{
                    t('Posts waiting to publish will appear here.', 'Las publicaciones pendientes aparecerán aquí.')
                }}</EmptyDescription>
            </EmptyHeader>
        </Empty>
    </section>
</template>
