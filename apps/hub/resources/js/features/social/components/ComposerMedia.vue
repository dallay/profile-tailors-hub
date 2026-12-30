<script lang="ts" setup>
import { GripVertical, ImagePlus, X } from '@lucide/vue';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useComposerUploads } from '@/features/social/composables/usePostComposer';
import { imageFiles, uploadImage } from '@/features/social/domain/media';
import { cn } from '@/lib/utils';
import MediaPickerDialog from './MediaPickerDialog.vue';

/** The post's images, in order. */
const images = defineModel<string[]>({ required: true });
const props = defineProps<{
    path: string;
    unsplash?: string;
    csrf: string;
    max: number;
    editable: boolean;
    /** Refreshes a media library; called even when the upload outlives this component. */
    invalidate: (path: string) => void;
}>();

const { t } = useI18n();
const pickerOpen = ref(false);
const pickerSource = ref<'library' | 'unsplash'>('library');
const uploading = ref(0);
const composerUploads = useComposerUploads();
const error = ref('');
const room = computed(() => props.max - images.value.length);
const dragging = ref<number | null>(null);

function openPicker(source: 'library' | 'unsplash') {
    pickerSource.value = source;
    pickerOpen.value = true;
}

function add(ids: string[]) {
    const fresh = ids.filter((id) => !images.value.includes(id));
    images.value = [...images.value, ...fresh].slice(0, props.max);
}

function remove(index: number) {
    images.value = images.value.filter((_, other) => other !== index);
}

/** Uploads dropped or pasted images and adds them to the post, up to its limit. */
async function upload(list: File[]) {
    const files = imageFiles(list);
    error.value = '';
    if (!files.length) {
        if (list.length) error.value = t('social.media.upload.onlyImages');
        return;
    }
    const fitting = files.slice(0, Math.max(room.value - uploading.value, 0));
    if (fitting.length < files.length) {
        error.value = t('social.media.composer.tooMany', { max: props.max });
    }
    await Promise.all(
        fitting.map(async (file) => {
            uploading.value++;
            if (composerUploads) composerUploads.value++;
            try {
                add([await uploadImage(props.path, props.csrf, file)]);
            } catch {
                error.value = t('social.media.upload.failed', { name: file.name });
            } finally {
                uploading.value--;
                if (composerUploads) composerUploads.value--;
            }
        }),
    );
    props.invalidate(props.path);
}

defineExpose({ upload });

function startMove(index: number, event: DragEvent) {
    dragging.value = index;
    event.dataTransfer?.setData('application/x-post-image', String(index));
    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
}

function moveTo(index: number) {
    const from = dragging.value;
    dragging.value = null;
    if (from === null || from === index) return;
    const next = [...images.value];
    const [moved] = next.splice(from, 1);
    next.splice(index, 0, moved);
    images.value = next;
}

/** Keyboard reordering: the arrow keys move the focused image one place. */
function nudge(index: number, step: -1 | 1) {
    const target = index + step;
    if (target < 0 || target >= images.value.length) return;
    dragging.value = index;
    moveTo(target);
}
</script>

<template>
    <div class="flex min-w-0 flex-col gap-2">
        <ul class="flex flex-wrap items-end gap-2" :aria-label="t('social.media.composer.images')">
            <li
                v-for="(id, index) in images"
                :key="id"
                :class="
                    cn(
                        'group/media relative size-20 overflow-hidden rounded-lg border bg-muted sm:size-24',
                        dragging === index && 'opacity-40',
                    )
                "
                :draggable="editable && images.length > 1"
                @dragend="dragging = null"
                @dragover.prevent
                @dragstart="startMove(index, $event)"
                @drop.prevent.stop="moveTo(index)"
            >
                <img :src="path + '/' + id" alt="" class="size-full object-cover" />
                <span
                    v-if="images.length > 1"
                    class="absolute bottom-1 left-1 grid size-5 place-items-center rounded-full bg-background/85 text-[0.625rem] font-semibold tabular-nums"
                    >{{ index + 1 }}</span
                >
                <template v-if="editable">
                    <button
                        v-if="images.length > 1"
                        :aria-label="t('social.media.composer.position', { position: index + 1, total: images.length })"
                        class="absolute top-1 left-1 grid size-6 cursor-grab place-items-center rounded-md bg-background/85 text-muted-foreground opacity-0 transition group-hover/media:opacity-100 focus-visible:opacity-100 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                        type="button"
                        @keydown.left.prevent="nudge(index, -1)"
                        @keydown.right.prevent="nudge(index, 1)"
                    >
                        <GripVertical class="size-3.5" />
                    </button>
                    <Button
                        :aria-label="t('social.media.composer.remove')"
                        class="absolute top-1 right-1 rounded-full"
                        size="icon-xs"
                        variant="secondary"
                        @click="remove(index)"
                    >
                        <X />
                    </Button>
                </template>
            </li>
            <li
                v-for="n in uploading"
                :key="'uploading-' + n"
                class="grid size-20 place-items-center rounded-lg border bg-muted sm:size-24"
            >
                <output
                    ><Spinner aria-hidden="true" /><span class="sr-only">{{
                        t('social.media.composer.uploading')
                    }}</span></output
                >
            </li>
            <li v-if="editable && room > uploading">
                <button
                    class="flex size-20 flex-col items-center justify-center gap-1.5 rounded-lg border border-dashed px-2 text-center text-xs text-muted-foreground transition-colors hover:border-ring hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none sm:size-24"
                    type="button"
                    @click="openPicker('library')"
                >
                    <ImagePlus aria-hidden="true" class="size-5" />
                    {{ images.length ? t('social.media.composer.addMore') : t('social.media.addImage') }}
                </button>
            </li>
            <li v-if="editable && unsplash && room > uploading" class="self-center">
                <Tooltip>
                    <TooltipTrigger as-child>
                        <Button
                            :aria-label="t('social.media.searchUnsplash')"
                            size="icon-sm"
                            variant="ghost"
                            @click="openPicker('unsplash')"
                        >
                            <svg aria-hidden="true" fill="currentColor" viewBox="0 0 24 24">
                                <path d="M7.5 6.75V0h9v6.75h-9zm9 3.75H24V24H0V10.5h7.5v6.75h9V10.5z" />
                            </svg>
                        </Button>
                    </TooltipTrigger>
                    <TooltipContent>{{ t('social.media.composer.unsplashTooltip') }}</TooltipContent>
                </Tooltip>
            </li>
        </ul>
        <p v-if="error" class="text-xs text-destructive" role="alert">{{ error }}</p>
        <MediaPickerDialog
            v-if="editable"
            v-model:open="pickerOpen"
            :attached="images"
            :csrf="csrf"
            :initial-source="pickerSource"
            :path="path"
            :room="room - uploading"
            :unsplash="unsplash"
            @add="add"
            :invalidate="invalidate"
        />
    </div>
</template>
