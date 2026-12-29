<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import ComposerChannelPicker from '@/features/social/components/ComposerChannelPicker.vue';
import ComposerCopyTabs from '@/features/social/components/ComposerCopyTabs.vue';
import ComposerEditor from '@/features/social/components/ComposerEditor.vue';
import ComposerFooter from '@/features/social/components/ComposerFooter.vue';
import ComposerNoChannels from '@/features/social/components/ComposerNoChannels.vue';
import ComposerPreviewPane from '@/features/social/components/ComposerPreviewPane.vue';
import { usePostComposerContext } from '@/features/social/composables/usePostComposer';
import { usePostLabels } from '@/features/social/composables/usePostLabels';
import type { ChannelAccount } from '@/features/social/domain/account-shares';
import { cn } from '@/lib/utils';
import SegmentedControl from '@/shared/components/SegmentedControl.vue';

defineProps<{
    accounts: ChannelAccount[];
    csrf: string;
    mediaBase: string;
    /** The Unsplash search path, when the server can search it. */
    unsplash?: string;
    invalidateMedia: (path: string) => void;
}>();

const { t } = useI18n();
const { stateLabel, errorText } = usePostLabels();
const {
    open,
    busy,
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
    composerPanel,
    mediaIds,
    maxMedia,
    authorName,
    previewWhen,
    editable,
    zone,
    toggleChannel,
    setChannelOverride,
    connect,
} = usePostComposerContext();
const panels = computed(() => [
    { value: 'edit' as const, label: t('social.composer.edit') },
    { value: 'preview' as const, label: t('social.composer.preview') },
]);
</script>

<template>
    <Dialog v-model:open="open">
        <DialogContent
            class="flex max-h-[92dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-5xl lg:h-[min(92dvh,48rem)]"
        >
            <DialogHeader class="border-b px-5 py-4 pr-12">
                <DialogTitle
                    >{{
                        selected
                            ? selected.idea
                                ? t('social.composer.editIdea')
                                : t('social.composer.editPost', { state: stateLabel(selected.state) })
                            : t('social.composer.createPost')
                    }}
                </DialogTitle>
                <DialogDescription>{{ composerDescription }} · {{ zone }}</DialogDescription>
            </DialogHeader>
            <SegmentedControl
                v-model="composerPanel"
                :label="t('social.composer.panels')"
                :options="panels"
                class="flex gap-1 border-b px-4 py-2 lg:hidden"
            />
            <div class="grid min-h-0 flex-1 overflow-y-auto lg:grid-cols-[minmax(0,1fr)_24rem] lg:overflow-hidden">
                <div
                    :class="
                        cn(
                            'flex min-w-0 flex-col gap-4 p-5 lg:overflow-y-auto',
                            composerPanel !== 'edit' && 'hidden lg:flex',
                        )
                    "
                >
                    <ComposerNoChannels
                        v-if="nothingToPostTo"
                        :busy="busy"
                        :connectable="connectableChannels"
                        @connect="connect"
                    />
                    <template v-else>
                        <div class="flex flex-col gap-2">
                            <ComposerChannelPicker
                                :accounts="accounts"
                                :busy="busy"
                                :channels="selected ? [selected.network] : selectableChannels"
                                :connectable="connectableChannels"
                                :locked="!!selected"
                                :selected="composerChannels"
                                @connect="connect"
                                @toggle="toggleChannel"
                            />
                            <p v-if="!selected && !selectedChannels.length" class="text-xs text-muted-foreground">
                                {{ t('social.composer.selectChannel') }}
                            </p>
                        </div>
                        <ComposerCopyTabs
                            v-if="!selected && selectedChannels.length > 1"
                            v-model="activeCopyTab"
                            :customized="activeTabCustomized"
                            :evaluations="channelEvaluations"
                            @customize="setChannelOverride"
                        />
                        <ComposerEditor
                            v-model:media-ids="mediaIds"
                            v-model:text="activeCopyText"
                            :active-tab="activeCopyTab"
                            :csrf="csrf"
                            :editable="editable"
                            :evaluations="channelEvaluations"
                            :invalidate="invalidateMedia"
                            :max-media="maxMedia"
                            :media-base="mediaBase"
                            :status="activeTextStatus"
                            :unsplash="unsplash"
                        />
                    </template>
                    <Alert v-if="selected?.error" variant="destructive">
                        <AlertDescription>{{ errorText(selected.error) }}</AlertDescription>
                    </Alert>
                </div>
                <ComposerPreviewPane
                    :active="composerPanel === 'preview'"
                    :author="authorName"
                    :evaluations="channelEvaluations"
                    :images="mediaIds.map((id) => mediaBase + '/' + id)"
                    :when="previewWhen"
                />
            </div>
            <ComposerFooter />
        </DialogContent>
    </Dialog>
</template>
