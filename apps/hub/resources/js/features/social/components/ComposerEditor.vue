<script lang="ts" setup>
import { ImagePlus } from '@lucide/vue';
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Textarea } from '@/components/ui/textarea';
import ComposerMedia from '@/features/social/components/ComposerMedia.vue';
import type { CopyTab } from '@/features/social/composables/usePostComposer';
import {
    channelDisplayName,
    type ChannelEvaluation,
    type PostTextStatus,
    type PublishingChannelKey,
} from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';

const props = defineProps<{
    activeTab: CopyTab;
    /** The open tab's text measured against the limit it must meet. */
    status: PostTextStatus;
    evaluations: ChannelEvaluation[];
    editable: boolean;
    maxMedia: number;
    csrf: string;
    mediaBase: string;
    unsplash?: string;
    invalidate: (path: string) => void;
}>();

const text = defineModel<string>('text', { required: true });
const mediaIds = defineModel<string[]>('mediaIds', { required: true });
const { t } = useI18n();
const composerMedia = ref<InstanceType<typeof ComposerMedia>>();
const droppingFiles = ref(false);

/** Files dragged from the desktop; images reordered inside the post are not uploads. */
function carriesFiles(event: DragEvent) {
    return Array.from(event.dataTransfer?.types ?? []).includes('Files');
}

function dragFiles(event: DragEvent, entering: boolean) {
    if (!props.editable || !carriesFiles(event)) return;
    event.preventDefault();
    droppingFiles.value = entering;
}

function leaveDrop(event: DragEvent) {
    const card = event.currentTarget as HTMLElement;
    if (!card.contains(event.relatedTarget as Node | null)) droppingFiles.value = false;
}

function dropFiles(event: DragEvent) {
    if (!props.editable || !carriesFiles(event)) return;
    event.preventDefault();
    droppingFiles.value = false;
    void composerMedia.value?.upload(Array.from(event.dataTransfer?.files ?? []));
}

function pasteImages(event: ClipboardEvent) {
    const files = Array.from(event.clipboardData?.files ?? []);
    if (!props.editable || !files.length) return;
    event.preventDefault();
    void composerMedia.value?.upload(files);
}

function overLimit(network: PublishingChannelKey, over: number) {
    return t('social.composer.overLimit', { count: over, network: channelDisplayName(network) }, over);
}
</script>

<template>
    <div
        :class="
            cn(
                'relative flex min-h-72 flex-1 flex-col rounded-xl border bg-background shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
                status.over && 'border-destructive focus-within:border-destructive focus-within:ring-destructive/20',
                droppingFiles && 'border-ring ring-3 ring-ring/50',
            )
        "
        @dragenter="dragFiles($event, true)"
        @dragleave="leaveDrop"
        @dragover="dragFiles($event, true)"
        @drop="dropFiles"
    >
        <div
            v-if="droppingFiles"
            class="pointer-events-none absolute inset-0 z-10 grid place-items-center rounded-xl bg-background/85 text-sm font-medium"
        >
            <span class="flex flex-col items-center gap-2">
                <ImagePlus aria-hidden="true" class="size-6" />
                {{ t('social.composer.dropImages') }}
            </span>
        </div>
        <Textarea
            v-model="text"
            :aria-invalid="status.over || undefined"
            :aria-label="
                activeTab === 'shared'
                    ? t('social.composer.postText')
                    : t('social.composer.channelPostText', { network: channelDisplayName(activeTab) })
            "
            :placeholder="t('social.composer.placeholder')"
            :readonly="!editable"
            aria-describedby="post-text-count"
            @paste="pasteImages"
            class="min-h-48 flex-1 resize-none rounded-none border-0 bg-transparent p-4 shadow-none focus-visible:ring-0 aria-invalid:ring-0 dark:bg-transparent"
        />
        <div class="flex flex-wrap items-end gap-3 border-t px-4 py-3">
            <ComposerMedia
                ref="composerMedia"
                v-model="mediaIds"
                :csrf="csrf"
                :editable="editable"
                :max="maxMedia"
                :path="mediaBase"
                :unsplash="unsplash"
                class="flex-1"
                :invalidate="invalidate"
            />
            <p
                id="post-text-count"
                aria-live="polite"
                class="ml-auto flex flex-wrap justify-end gap-x-3 text-xs text-muted-foreground tabular-nums"
            >
                <span
                    v-for="evaluation in evaluations"
                    :key="evaluation.network"
                    :class="cn(evaluation.status.over && 'font-medium text-destructive')"
                >
                    <template v-if="evaluations.length > 1">{{ channelDisplayName(evaluation.network) }} </template
                    >{{ evaluation.status.count }} / {{ evaluation.status.max }}
                    <template v-if="evaluation.status.over">
                        ·
                        {{ overLimit(evaluation.network, evaluation.status.count - evaluation.status.max) }}
                    </template>
                </span>
            </p>
        </div>
    </div>
</template>
