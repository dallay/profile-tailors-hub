<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionEmptyState, { type EmptyStateAction } from '@/components/ActionEmptyState.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import PublishingTimeline from '@/features/social/components/PublishingTimeline.vue';
import { usePostLabels } from '@/features/social/composables/usePostLabels';
import type { PublishingPost } from '@/features/social/domain/posts';
import type { PublishingView } from '@/lib/application-navigation';

const props = defineProps<{
    view: PublishingView;
    entries: PublishingPost[];
    mediaBase: string;
    zone: string;
    connected: boolean;
    driver: string;
    busy: boolean;
}>();

const emit = defineEmits<{ edit: [id: string]; create: []; connect: [] }>();
const { t } = useI18n();
const { stateLabel, errorText } = usePostLabels();
const emptyState = computed(() => {
    switch (props.view) {
        case 'ideas':
            return [t('social.page.empty.ideas.title'), t('social.page.empty.ideas.description')];
        case 'drafts':
            return [t('social.page.empty.drafts.title'), t('social.page.empty.drafts.description')];
        case 'queue':
            return [t('social.page.empty.queue.title'), t('social.page.empty.queue.description')];
        case 'published':
            return [t('social.page.empty.published.title'), t('social.page.empty.published.description')];
        case 'attention':
            return [t('social.page.empty.attention.title'), t('social.page.empty.attention.description')];
        default:
            return [t('social.page.empty.list.title'), t('social.page.empty.list.description')];
    }
});
const emptyListActions = computed<EmptyStateAction[]>(() => {
    if (props.view === 'attention') return [];
    const primaryLabel =
        props.view === 'ideas'
            ? t('social.page.emptyActions.idea')
            : props.view === 'drafts'
              ? t('social.page.emptyActions.draft')
              : t('social.page.emptyActions.post');
    const actions: EmptyStateAction[] = [{ label: primaryLabel, onClick: () => emit('create') }];
    if (!props.connected && props.driver !== 'disabled') {
        actions.push({
            label:
                props.driver === 'simulated'
                    ? t('social.page.emptyActions.simulator')
                    : t('social.page.emptyActions.connect'),
            onClick: () => emit('connect'),
            disabled: props.busy,
        });
    }
    return actions;
});
</script>

<template>
    <div class="flex min-w-0 flex-col gap-4">
        <Alert v-if="view === 'attention' && entries.length" class="mx-auto max-w-3xl">
            <AlertDescription>{{ t('social.page.attentionHelp') }}</AlertDescription>
        </Alert>
        <PublishingTimeline
            v-if="entries.length"
            :entries="entries"
            :error-label="errorText"
            :media-base="mediaBase"
            :state-label="stateLabel"
            :zone="zone"
            @edit="emit('edit', $event)"
        />
        <ActionEmptyState
            v-else
            :actions="emptyListActions"
            :description="emptyState[1]"
            :title="emptyState[0]"
            class="mx-auto w-full max-w-3xl rounded-xl border border-dashed"
            title-as="h2"
        />
    </div>
</template>
