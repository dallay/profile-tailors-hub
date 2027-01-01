<script lang="ts" setup>
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import ComposerChannelPicker from '@/modules/social/presentation/components/ComposerChannelPicker.vue';
import ComposerChannelSummary from '@/modules/social/presentation/components/ComposerChannelSummary.vue';
import ComposerChannelEditor from '@/modules/social/presentation/components/ComposerChannelEditor.vue';
import ComposerEditor from '@/modules/social/presentation/components/ComposerEditor.vue';
import ComposerFooter from '@/modules/social/presentation/components/ComposerFooter.vue';
import ComposerNoChannels from '@/modules/social/presentation/components/ComposerNoChannels.vue';
import ComposerPreviewPane from '@/modules/social/presentation/components/ComposerPreviewPane.vue';
import ComposerThreadEditor from '@/modules/social/presentation/components/ComposerThreadEditor.vue';
import { usePostComposerContext } from '@/modules/social/application/usePostComposer';
import { usePostLabels } from '@/modules/social/application/usePostLabels';
import { boundAccount, channelAccount, postAccount, type ChannelAccount } from '@/modules/social/domain/account-shares';
import { channelDisplayName, type ChannelEvaluation } from '@/modules/social/domain/composer';
import { previewAuthor } from '@/modules/social/domain/preview';
import { cn } from '@/lib/utils';
import SegmentedControl from '@/shared/components/SegmentedControl.vue';

const props = defineProps<{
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
    step,
    multiChannel,
    singleChannelThreads,
    sharedTextStatus,
    channelEvaluations,
    composerDescription,
    composerPanel,
    body,
    mediaIds,
    maxMedia,
    authorName,
    previewWhen,
    editable,
    zone,
    toggleChannel,
    setChannelBody,
    setChannelMedia,
    setThreadsItems,
    resetChannel,
    connect,
    uploads,
} = usePostComposerContext();

/** The profile a channel's post goes out as: the account it goes through, or the post's author. */
function authorFor(evaluation: ChannelEvaluation) {
    const entry = selected.value;
    const usePostProfile = entry && (!editable.value || Boolean(boundAccount(entry)));
    const account =
        entry && usePostProfile
            ? postAccount(props.accounts, entry)
            : channelAccount(props.accounts, entry?.network ?? evaluation.network);
    const profile =
        entry && !entry.mine && !usePostProfile && account?.visibility !== 'workspace' ? undefined : account;
    const name = profile?.displayName || authorName.value || channelDisplayName(evaluation.network);
    return previewAuthor(name, profile?.avatarUrl);
}
/** While customizing, one channel's post is open; the others fold to a line. */
const openChannel = ref<string>();
watch(
    () => [step.value, channelEvaluations.value.map((item) => item.network).join()] as const,
    () => {
        const networks = channelEvaluations.value.map((item) => item.network);
        if (!openChannel.value || !networks.includes(openChannel.value as never)) openChannel.value = networks[0];
    },
    { immediate: true },
);
/** The preview follows the channel being customized; writing once previews every channel. */
const previewed = computed(() =>
    step.value === 'customize'
        ? channelEvaluations.value.filter((item) => item.network === openChannel.value)
        : channelEvaluations.value,
);

const panels = computed(() => [
    { value: 'edit' as const, label: t('social.composer.edit') },
    { value: 'preview' as const, label: t('social.composer.preview') },
]);
const dialogTitle = computed(() => {
    if (!selected.value) return t('social.composer.createPost');
    return editable.value
        ? t('social.composer.editPost', { state: stateLabel(selected.value.state) })
        : t('social.composer.viewPost', { state: stateLabel(selected.value.state) });
});
</script>

<template>
    <Dialog v-model:open="open">
        <DialogContent
            class="flex max-h-[92dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-5xl lg:h-[min(92dvh,48rem)]"
        >
            <DialogHeader class="border-b px-5 py-4 pr-12">
                <DialogTitle>{{ dialogTitle }}</DialogTitle>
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
                        <template v-if="step === 'customize'">
                            <p class="text-sm text-muted-foreground">{{ t('social.composer.customizeHint') }}</p>
                            <template v-for="evaluation in channelEvaluations" :key="evaluation.network">
                                <ComposerChannelSummary
                                    v-if="evaluation.network !== openChannel"
                                    :disabled="uploads > 0"
                                    :evaluation="evaluation"
                                    :media-base="mediaBase"
                                    @open="openChannel = evaluation.network"
                                />
                                <ComposerChannelEditor
                                    v-else
                                    :author="authorFor(evaluation)"
                                    :csrf="csrf"
                                    :editable="editable"
                                    :uploading="uploads > 0"
                                    :evaluation="evaluation"
                                    :invalidate="invalidateMedia"
                                    :media-base="mediaBase"
                                    :unsplash="unsplash"
                                    @body="(value) => setChannelBody(evaluation.network, value)"
                                    @media="(ids) => setChannelMedia(evaluation.network, ids)"
                                    @thread-items="setThreadsItems"
                                    @reset="resetChannel(evaluation.network)"
                                />
                            </template>
                        </template>
                        <ComposerThreadEditor
                            v-else-if="singleChannelThreads && channelEvaluations[0]"
                            :author="authorFor(channelEvaluations[0])"
                            :csrf="csrf"
                            :editable="editable"
                            :evaluation="channelEvaluations[0]"
                            :invalidate="invalidateMedia"
                            :media-base="mediaBase"
                            :unsplash="unsplash"
                            count-id="post-text-count"
                            @update:items="setThreadsItems"
                        />
                        <ComposerEditor
                            v-else
                            v-model:media-ids="mediaIds"
                            v-model:text="body"
                            :csrf="csrf"
                            :editable="editable"
                            :evaluations="multiChannel ? channelEvaluations : undefined"
                            :invalidate="invalidateMedia"
                            :label="t('social.composer.postText')"
                            :max-media="maxMedia"
                            :media="multiChannel ? undefined : channelEvaluations[0]?.media"
                            :media-base="mediaBase"
                            :network="multiChannel ? undefined : composerChannels[0]"
                            :status="sharedTextStatus"
                            :unsplash="unsplash"
                            count-id="post-text-count"
                        />
                    </template>
                    <Alert v-if="selected?.error" variant="destructive">
                        <AlertDescription>{{ errorText(selected.error) }}</AlertDescription>
                    </Alert>
                </div>
                <ComposerPreviewPane
                    :active="composerPanel === 'preview'"
                    :author-for="authorFor"
                    :evaluations="previewed"
                    :media-base="mediaBase"
                    :when="previewWhen"
                />
            </div>
            <ComposerFooter />
        </DialogContent>
    </Dialog>
</template>
