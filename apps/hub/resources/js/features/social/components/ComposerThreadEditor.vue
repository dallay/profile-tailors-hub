<script lang="ts" setup>
import { ArrowDown, ArrowUp, GripVertical, ImagePlus, Plus, Trash2 } from '@lucide/vue';
import { computed, onBeforeUnmount, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { useComposerUploads } from '@/features/social/composables/usePostComposer';
import {
    addThreadItem,
    channelDisplayName,
    createThreadItem,
    MAX_THREADS_CHAIN_ITEMS,
    moveThreadItem,
    removeThreadItem,
    type ChannelEvaluation,
    type ThreadDraftItem,
} from '@/features/social/domain/composer';
import { initials, type PreviewAuthor } from '@/features/social/domain/preview';
import { cn } from '@/lib/utils';
import MediaAttachments from '@/shared/components/MediaAttachments.vue';

const props = defineProps<{
    evaluation: ChannelEvaluation;
    author: PreviewAuthor;
    /** The id of the root item counter, unique in the dialog. */
    countId: string;
    editable: boolean;
    csrf: string;
    mediaBase: string;
    unsplash?: string;
    invalidate: (path: string) => void;
}>();

const emit = defineEmits<{
    'update:items': [items: ThreadDraftItem[]];
}>();

const { t } = useI18n();
const composerUploads = useComposerUploads();

/** Per-item uploading counts so the composer holds back sending while any thread item uploads. */
const itemUploads = ref<Record<string, number>>({});
const totalUploading = ref(0);

function setItemUploading(itemId: string, count: number) {
    const prev = itemUploads.value[itemId] ?? 0;
    if (prev === count) return;
    itemUploads.value = { ...itemUploads.value, [itemId]: count };
    const delta = count - prev;
    totalUploading.value += delta;
    if (composerUploads) composerUploads.value += delta;
}

onBeforeUnmount(() => {
    if (composerUploads && totalUploading.value > 0) {
        composerUploads.value -= totalUploading.value;
    }
});

const items = computed<ThreadDraftItem[]>(() => {
    if (props.evaluation.threadItems && props.evaluation.threadItems.length > 0) {
        return props.evaluation.threadItems.map((item) => ({
            id: item.id,
            body: item.body,
            mediaIds: [...item.mediaIds],
        }));
    }
    return [createThreadItem(props.evaluation.body, props.evaluation.mediaIds)];
});

const evaluatedItems = computed(() => {
    if (props.evaluation.threadItems && props.evaluation.threadItems.length > 0) {
        return props.evaluation.threadItems;
    }
    return [
        {
            id: items.value[0].id,
            body: props.evaluation.body,
            mediaIds: props.evaluation.mediaIds,
            status: props.evaluation.status,
            media: props.evaluation.media,
        },
    ];
});

const maxItems = computed(() => props.evaluation.maxThreadItems || MAX_THREADS_CHAIN_ITEMS);
const canAdd = computed(() => props.editable && items.value.length < maxItems.value);
const networkName = channelDisplayName('threads');

const mediaRefs = ref<Record<string, InstanceType<typeof MediaAttachments> | null>>({});
function bindMediaRef(id: string, el: unknown) {
    mediaRefs.value[id] = el as InstanceType<typeof MediaAttachments> | null;
}

const droppingItemId = ref<string | null>(null);
const draggingIndex = ref<number | null>(null);
const dragOverIndex = ref<number | null>(null);

function carriesFiles(event: DragEvent) {
    return Array.from(event.dataTransfer?.types ?? []).includes('Files');
}

function updateItemBody(index: number, value: string) {
    const next = items.value.map((item, i) => (i === index ? { ...item, body: value } : item));
    emit('update:items', next);
}

function updateItemMedia(index: number, ids: string[]) {
    const next = items.value.map((item, i) => (i === index ? { ...item, mediaIds: [...ids] } : item));
    emit('update:items', next);
}

function appendItem() {
    if (!canAdd.value) return;
    emit('update:items', addThreadItem(items.value, maxItems.value));
}

function deleteItem(index: number) {
    if (!props.editable || items.value.length <= 1) return;
    const removed = items.value[index];
    if (removed) setItemUploading(removed.id, 0);
    emit('update:items', removeThreadItem(items.value, index));
}

function reorderItem(from: number, to: number) {
    if (!props.editable || from === to) return;
    emit('update:items', moveThreadItem(items.value, from, to));
}

function onCardDragStart(index: number, event: DragEvent) {
    if (!props.editable || items.value.length <= 1) return;
    draggingIndex.value = index;
    if (event.dataTransfer) {
        event.dataTransfer.effectAllowed = 'move';
        event.dataTransfer.setData('text/plain', String(index));
    }
}

function onCardDragOver(index: number, itemId: string, event: DragEvent) {
    if (!props.editable) return;
    if (carriesFiles(event)) {
        event.preventDefault();
        droppingItemId.value = itemId;
        return;
    }
    if (draggingIndex.value !== null && draggingIndex.value !== index) {
        event.preventDefault();
        dragOverIndex.value = index;
    }
}

function onCardDragLeave(itemId: string, event: DragEvent) {
    const card = event.currentTarget as HTMLElement;
    if (!card.contains(event.relatedTarget as Node | null)) {
        if (droppingItemId.value === itemId) droppingItemId.value = null;
        dragOverIndex.value = null;
    }
}

function onCardDrop(index: number, itemId: string, event: DragEvent) {
    if (!props.editable) return;
    if (carriesFiles(event)) {
        event.preventDefault();
        droppingItemId.value = null;
        void mediaRefs.value[itemId]?.upload(Array.from(event.dataTransfer?.files ?? []));
        return;
    }
    if (draggingIndex.value !== null && draggingIndex.value !== index) {
        event.preventDefault();
        reorderItem(draggingIndex.value, index);
    }
    draggingIndex.value = null;
    dragOverIndex.value = null;
}

function onCardDragEnd() {
    draggingIndex.value = null;
    dragOverIndex.value = null;
}

function pasteImages(itemId: string, event: ClipboardEvent) {
    const files = Array.from(event.clipboardData?.files ?? []);
    if (!props.editable || !files.length) return;
    event.preventDefault();
    void mediaRefs.value[itemId]?.upload(files);
}

function itemCountId(index: number, itemId: string) {
    return index === 0 ? props.countId : `${props.countId}-${itemId}`;
}

function overLimit(over: number) {
    return t('social.composer.overLimit', { count: over, network: networkName }, over);
}
</script>

<template>
    <div class="flex flex-col">
        <div v-for="(item, index) in evaluatedItems" :key="item.id" class="flex gap-3">
            <!-- Left thread rail: avatar + vertical connector line -->
            <div class="flex w-9 shrink-0 flex-col items-center pt-1">
                <Avatar class="size-9 shrink-0">
                    <AvatarImage v-if="author.avatarUrl" :src="author.avatarUrl" alt="" />
                    <AvatarFallback class="text-xs font-semibold">{{ initials(author.name) }}</AvatarFallback>
                </Avatar>
                <div
                    v-if="index < evaluatedItems.length - 1 || canAdd"
                    aria-hidden="true"
                    class="my-1.5 w-0.5 flex-1 rounded-full bg-border"
                />
            </div>

            <!-- Thread item card -->
            <div
                :class="
                    cn(
                        'relative mb-3 flex min-w-0 flex-1 flex-col rounded-xl border bg-background shadow-xs transition-[color,box-shadow,border-color] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
                        item.status.over &&
                            'border-destructive focus-within:border-destructive focus-within:ring-destructive/20',
                        droppingItemId === item.id && 'border-ring ring-3 ring-ring/50',
                        dragOverIndex === index && 'border-primary ring-2 ring-primary/30',
                        draggingIndex === index && 'opacity-60',
                    )
                "
                :draggable="editable && evaluatedItems.length > 1"
                @dragend="onCardDragEnd"
                @dragenter="onCardDragOver(index, item.id, $event)"
                @dragleave="onCardDragLeave(item.id, $event)"
                @dragover="onCardDragOver(index, item.id, $event)"
                @dragstart="onCardDragStart(index, $event)"
                @drop="onCardDrop(index, item.id, $event)"
            >
                <div
                    v-if="droppingItemId === item.id"
                    class="pointer-events-none absolute inset-0 z-10 grid place-items-center rounded-xl bg-background/85 text-sm font-medium"
                >
                    <span class="flex flex-col items-center gap-2">
                        <ImagePlus aria-hidden="true" class="size-6" />
                        {{ t('social.composer.dropImages') }}
                    </span>
                </div>

                <!-- Card header with handle, reorder controls, and remove button -->
                <div class="flex items-center gap-1.5 border-b px-3 py-2">
                    <span
                        v-if="editable && evaluatedItems.length > 1"
                        :aria-label="t('social.composer.thread.drag', { index: index + 1 })"
                        class="cursor-grab text-muted-foreground hover:text-foreground active:cursor-grabbing"
                        title="Drag to reorder"
                    >
                        <GripVertical aria-hidden="true" class="size-4" />
                    </span>
                    <span class="truncate text-xs font-semibold">{{ author.handle }}</span>
                    <span
                        v-if="evaluatedItems.length > 1"
                        class="rounded-full bg-muted px-2 py-0.5 text-[0.6875rem] font-medium text-muted-foreground tabular-nums"
                    >
                        {{ index + 1 }} / {{ evaluatedItems.length }}
                    </span>
                    <div v-if="editable && evaluatedItems.length > 1" class="ml-auto flex items-center gap-0.5">
                        <Button
                            :aria-label="t('social.composer.thread.moveUp', { index: index + 1 })"
                            :disabled="index === 0"
                            class="size-7 text-muted-foreground"
                            size="icon"
                            type="button"
                            variant="ghost"
                            @click="reorderItem(index, index - 1)"
                        >
                            <ArrowUp class="size-3.5" />
                        </Button>
                        <Button
                            :aria-label="t('social.composer.thread.moveDown', { index: index + 1 })"
                            :disabled="index === evaluatedItems.length - 1"
                            class="size-7 text-muted-foreground"
                            size="icon"
                            type="button"
                            variant="ghost"
                            @click="reorderItem(index, index + 1)"
                        >
                            <ArrowDown class="size-3.5" />
                        </Button>
                        <Button
                            :aria-label="t('social.composer.thread.remove', { index: index + 1 })"
                            class="size-7 text-muted-foreground hover:text-destructive"
                            size="icon"
                            type="button"
                            variant="ghost"
                            @click="deleteItem(index)"
                        >
                            <Trash2 class="size-3.5" />
                        </Button>
                    </div>
                </div>

                <!-- Textarea -->
                <Textarea
                    :aria-describedby="itemCountId(index, item.id)"
                    :aria-invalid="item.status.over || undefined"
                    :aria-label="
                        evaluatedItems.length > 1
                            ? t('social.composer.thread.postLabel', {
                                  index: index + 1,
                                  total: evaluatedItems.length,
                              })
                            : t('social.composer.channelPostText', { network: networkName })
                    "
                    :model-value="item.body"
                    :placeholder="
                        index === 0
                            ? t('social.composer.thread.placeholder')
                            : t('social.composer.thread.replyPlaceholder')
                    "
                    :readonly="!editable"
                    class="min-h-24 resize-none rounded-none border-0 bg-transparent px-3.5 py-3 shadow-none focus-visible:ring-0 aria-invalid:ring-0 dark:bg-transparent"
                    @paste="pasteImages(item.id, $event)"
                    @update:model-value="(val) => updateItemBody(index, String(val))"
                />

                <!-- Per-item media attachments & counter -->
                <div class="flex flex-wrap items-end gap-3 border-t px-3.5 py-2.5">
                    <MediaAttachments
                        :ref="(el) => bindMediaRef(item.id, el)"
                        :csrf="csrf"
                        :editable="editable"
                        :invalidate="invalidate"
                        :max="item.media.max"
                        :model-value="item.mediaIds"
                        :path="mediaBase"
                        :unsplash="unsplash"
                        :uploading="itemUploads[item.id] ?? 0"
                        class="flex-1"
                        @update:model-value="(ids) => updateItemMedia(index, ids)"
                        @update:uploading="(count) => setItemUploading(item.id, count)"
                    />
                    <p
                        :id="itemCountId(index, item.id)"
                        aria-live="polite"
                        class="ml-auto flex flex-col items-end gap-0.5 text-xs text-muted-foreground tabular-nums"
                    >
                        <span :class="cn(item.status.over && 'font-medium text-destructive')">
                            {{ item.status.count }} / {{ item.status.max }}
                            <template v-if="item.status.over">
                                · {{ overLimit(item.status.count - item.status.max) }}</template
                            >
                        </span>
                        <span v-if="item.media.over" class="font-medium text-destructive">
                            {{
                                t(
                                    'social.composer.mediaOver',
                                    { network: networkName, max: item.media.max },
                                    item.media.max,
                                )
                            }}
                        </span>
                    </p>
                </div>
            </div>
        </div>

        <!-- Add to thread row -->
        <div v-if="editable" class="flex items-center gap-3">
            <div aria-hidden="true" class="flex w-9 shrink-0 justify-center">
                <Avatar class="size-5">
                    <AvatarImage v-if="author.avatarUrl" :src="author.avatarUrl" alt="" />
                    <AvatarFallback class="text-[0.5625rem] font-semibold">{{ initials(author.name) }}</AvatarFallback>
                </Avatar>
            </div>
            <Button
                :disabled="!canAdd"
                class="gap-1.5 text-muted-foreground hover:text-foreground"
                size="sm"
                type="button"
                variant="outline"
                @click="appendItem"
            >
                <Plus class="size-3.5" />
                {{ t('social.composer.thread.add') }}
            </Button>
            <span v-if="evaluatedItems.length > 1" class="text-xs text-muted-foreground tabular-nums">
                {{ evaluatedItems.length }} / {{ maxItems }}
            </span>
            <span v-if="evaluatedItems.length >= maxItems" class="text-xs text-muted-foreground">
                {{ t('social.composer.thread.limitReached', { max: maxItems }) }}
            </span>
        </div>
    </div>
</template>
