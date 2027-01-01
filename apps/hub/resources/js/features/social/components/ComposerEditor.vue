<script lang="ts" setup>
import { ImagePlus } from '@lucide/vue';
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Textarea } from '@/components/ui/textarea';
import { useComposerUploads } from '@/features/social/composables/usePostComposer';
import {
    channelDisplayName,
    type ChannelEvaluation,
    type MediaStatus,
    type PostTextStatus,
} from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';
import MediaAttachments from '@/shared/components/MediaAttachments.vue';

const props = defineProps<{
    label: string;
    /** The channel this editor writes for; none when it writes the post every channel shares. */
    network?: string;
    /** The text measured against the channel's limit; none when several channels each measure it. */
    status: PostTextStatus | null;
    media?: MediaStatus;
    /** Per-channel evaluations when editing a shared post for multiple channels in Step 1. */
    evaluations?: ChannelEvaluation[];
    /** The id of the counter, unique in the dialog. */
    countId: string;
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
const composerMedia = ref<InstanceType<typeof MediaAttachments>>();
// Every channel editor adds its uploads to the composer's count, which holds back sending.
const uploading = ref(0);
const composerUploads = useComposerUploads();
watch(uploading, (count, before) => {
    if (composerUploads) composerUploads.value += count - before;
});
// An editor closed mid-upload stops hearing about it; its uploads no longer hold the composer.
onBeforeUnmount(() => {
    if (composerUploads) composerUploads.value -= uploading.value;
});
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

const networkName = () => (props.network ? channelDisplayName(props.network) : '');

function overLimit(over: number, network?: string) {
    return t(
        'social.composer.overLimit',
        { count: over, network: network ? channelDisplayName(network) : networkName() },
        over,
    );
}

const mediaOverEvaluations = computed(() => props.evaluations?.filter((item) => item.media.over) ?? []);
const hasCounter = computed(() => Boolean(props.status || props.media?.over || props.evaluations?.length));
const hasError = computed(() =>
    Boolean(
        props.status?.over ||
        props.media?.over ||
        props.evaluations?.some((item) => item.status.over || item.media.over),
    ),
);
</script>

<template>
    <div
        :class="
            cn(
                'relative flex min-h-72 flex-1 flex-col rounded-xl border bg-background shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
                hasError && 'border-destructive focus-within:border-destructive focus-within:ring-destructive/20',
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
            :aria-describedby="hasCounter ? countId : undefined"
            :aria-invalid="hasError || undefined"
            :aria-label="label"
            :placeholder="t('social.composer.placeholder')"
            :readonly="!editable"
            @paste="pasteImages"
            class="min-h-48 flex-1 resize-none rounded-none border-0 bg-transparent p-4 shadow-none focus-visible:ring-0 aria-invalid:ring-0 dark:bg-transparent"
        />
        <div class="flex flex-wrap items-end gap-3 border-t px-4 py-3">
            <MediaAttachments
                ref="composerMedia"
                v-model="mediaIds"
                v-model:uploading="uploading"
                :csrf="csrf"
                :editable="editable"
                :max="maxMedia"
                :path="mediaBase"
                :unsplash="unsplash"
                class="flex-1"
                :invalidate="invalidate"
            />
            <div
                v-if="hasCounter"
                :id="countId"
                aria-live="polite"
                class="ml-auto flex flex-col items-end gap-1 text-xs text-muted-foreground tabular-nums"
            >
                <template v-if="evaluations?.length">
                    <ul class="flex flex-wrap items-center justify-end gap-x-3 gap-y-1">
                        <li
                            v-for="item in evaluations"
                            :key="item.network"
                            :class="
                                cn(
                                    'inline-flex flex-wrap items-center justify-end gap-x-1',
                                    item.status.over && 'font-medium text-destructive',
                                )
                            "
                        >
                            <SocialProviderIcon :provider="item.network" class="size-3 shrink-0" />
                            <span>{{ channelDisplayName(item.network) }}</span>
                            <span>{{ item.status.count }} / {{ item.status.max }}</span>
                            <span v-if="item.status.over">
                                · {{ overLimit(item.status.count - item.status.max, item.network) }}
                            </span>
                        </li>
                    </ul>
                    <span
                        v-for="item in mediaOverEvaluations"
                        :key="`${item.network}-media`"
                        class="font-medium text-destructive"
                    >
                        {{
                            t(
                                'social.composer.mediaOver',
                                { network: channelDisplayName(item.network), max: item.media.max },
                                item.media.max,
                            )
                        }}
                    </span>
                </template>
                <template v-else>
                    <span v-if="status" :class="cn(status.over && 'font-medium text-destructive')"
                        >{{ status.count }} / {{ status.max }}
                        <template v-if="status.over"> · {{ overLimit(status.count - status.max) }}</template>
                    </span>
                    <span v-if="media?.over" class="font-medium text-destructive">
                        {{ t('social.composer.mediaOver', { network: networkName(), max: media.max }, media.max) }}
                    </span>
                </template>
            </div>
        </div>
    </div>
</template>
