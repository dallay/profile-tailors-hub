<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { channelDisplayName } from '@/features/social/domain/composer';
import type { PublishingPost } from '@/features/social/domain/posts';

defineProps<{
    drafts: PublishingPost[];
    /** The server's count, which can exceed the drafts this page holds. */
    total: number;
}>();

const emit = defineEmits<{ edit: [entry: PublishingPost]; openDrafts: [] }>();
const { t } = useI18n();
</script>

<template>
    <aside
        :aria-label="t('social.calendar.undated.title')"
        class="grid content-start gap-2 rounded-xl border bg-muted/30 p-3"
    >
        <h2 class="text-sm font-semibold">
            {{ t('social.calendar.undated.title') }}
            <span class="font-normal text-muted-foreground tabular-nums">{{ total }}</span>
        </h2>
        <p v-if="!total" class="text-sm text-muted-foreground">
            {{ t('social.calendar.undated.empty') }}
        </p>
        <p v-else-if="total > drafts.length" class="text-xs text-muted-foreground">
            {{ t('social.calendar.undated.partial', { shown: drafts.length, total }) }}
            <Button class="h-auto p-0 text-xs" size="sm" variant="link" @click="emit('openDrafts')"
                >{{ t('social.calendar.undated.open') }}
            </Button>
        </p>
        <ul v-if="drafts.length" class="grid max-h-[28rem] gap-1 overflow-y-auto">
            <li v-for="entry in drafts" :key="entry.id">
                <button
                    :aria-label="t('social.calendar.undated.openDraft', { body: entry.body })"
                    class="w-full rounded-lg border bg-card px-3 py-2 text-left text-sm shadow-xs transition-colors hover:border-ring/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                    type="button"
                    @click="emit('edit', entry)"
                >
                    <Badge variant="outline" class="mb-1 text-[10px]">{{ channelDisplayName(entry.network) }}</Badge>
                    <span class="line-clamp-2 break-words">{{ entry.body }}</span>
                </button>
            </li>
        </ul>
    </aside>
</template>
