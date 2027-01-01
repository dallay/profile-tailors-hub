<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { channelDisplayName, type ChannelEvaluation } from '@/features/social/domain/composer';

/** A channel's post folded to one line while another channel is being edited. */
const props = defineProps<{ evaluation: ChannelEvaluation; mediaBase: string; disabled?: boolean }>();
const emit = defineEmits<{ open: [] }>();
const { t } = useI18n();

const name = computed(() => channelDisplayName(props.evaluation.network));
const firstImage = computed(() => props.evaluation.mediaIds[0]);
const threadCount = computed(() => props.evaluation.threadItems?.length ?? 1);
const anyOver = computed(() =>
    props.evaluation.threadItems?.length
        ? props.evaluation.threadItems.some((item) => item.status.over)
        : props.evaluation.status.over,
);
</script>

<template>
    <button
        class="flex w-full min-w-0 items-center gap-3 rounded-xl border bg-card px-3 py-2 text-left shadow-xs transition-colors hover:border-ring/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
        :disabled="disabled"
        type="button"
        @click="emit('open')"
    >
        <span class="grid size-7 shrink-0 place-items-center rounded-md bg-muted">
            <SocialProviderIcon :provider="evaluation.network" class="size-4" />
        </span>
        <span class="min-w-0 flex-1 truncate text-sm text-muted-foreground">
            <span class="sr-only">{{ t('social.composer.editChannel', { network: name }) }}: </span>
            {{ evaluation.body || t('social.composer.emptyChannel') }}
        </span>
        <Badge v-if="threadCount > 1" variant="secondary">
            {{ t('social.composer.thread.count', { count: threadCount }, threadCount) }}
        </Badge>
        <Badge v-if="anyOver" variant="destructive">{{ evaluation.status.count }}/{{ evaluation.status.max }}</Badge>
        <img
            v-if="firstImage"
            :src="`${mediaBase}/${firstImage}`"
            alt=""
            class="size-10 shrink-0 rounded-md border object-cover"
        />
    </button>
</template>
