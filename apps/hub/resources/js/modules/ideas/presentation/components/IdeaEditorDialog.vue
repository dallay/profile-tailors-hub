<script lang="ts" setup>
import { Smile, Trash2 } from '@lucide/vue';
import { computed, nextTick, ref, useId, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Textarea } from '@/components/ui/textarea';
import EmojiGrid from '@/modules/ideas/presentation/components/EmojiGrid.vue';
import TagBadge from '@/modules/ideas/presentation/components/TagBadge.vue';
import TagPicker from '@/modules/ideas/presentation/components/TagPicker.vue';
import type { IdeaDetail, IdeaInput } from '@/modules/ideas/application/useIdeaBoard';
import type { IdeaDraft, IdeaTag, TagColor } from '@/modules/ideas/domain/board';
import MediaAttachments from '@/shared/components/MediaAttachments.vue';

const props = defineProps<{
    open: boolean;
    /** The idea being edited; null writes a new one. */
    ideaId: string | null;
    /** The column a new idea joins. */
    groupId: string | null;
    canDelete: boolean;
    tags: IdeaTag[];
    destinations: { id: string | null; label: string }[];
    busy: boolean;
    error: string | null;
    workspaceId: string;
    csrfToken: string;
    load: (id: string) => Promise<IdeaDetail | null>;
    createTag: (name: string, color: TagColor) => Promise<string | null>;
    /** The workspace's Unsplash search, when the server has a key for it. */
    unsplash?: string;
    /** What a new idea starts with, such as an article saved from a feed. */
    draft?: IdeaDraft | null;
}>();

const emit = defineEmits<{
    'update:open': [value: boolean];
    save: [input: IdeaInput];
    delete: [];
}>();

const { t } = useI18n();
const ids = { title: useId(), body: useId(), group: useId(), private: useId() };

const loading = ref(false);
const title = ref('');
const body = ref('');
const tagIds = ref<string[]>([]);
const mediaIds = ref<string[]>([]);
const group = ref<string>('');
const startingGroup = ref<string>('');
const hidden = ref(false);
const revision = ref<number | undefined>();
const source = ref<string | null>(null);
const confirming = ref(false);
const emojiOpen = ref(false);
const uploading = ref(0);
const imageFailed = ref(false);
const notes = ref<{ $el: HTMLTextAreaElement } | null>(null);
const titleField = ref<{ $el: HTMLInputElement } | null>(null);

/** The server's limits on an idea's notes and images. */
const NOTES_MAX = 20000;
const MAX_IMAGES = 20;
const library = computed(() => `/w/${props.workspaceId}/media`);
const editing = computed(() => props.ideaId !== null);
const empty = computed(() => !title.value.trim() && !body.value.trim());
const chosenTags = computed(() => props.tags.filter((tag) => tagIds.value.includes(tag.id)));
const sourceHost = computed(() => {
    try {
        return source.value ? new URL(source.value).host : null;
    } catch {
        return null;
    }
});

// Each opening is a session; answers that arrive for an earlier one are dropped.
let session = 0;

watch(
    () => [props.open, props.ideaId] as const,
    async ([open, id]) => {
        const current = ++session;
        loading.value = false;
        if (!open) return;
        title.value = '';
        body.value = '';
        tagIds.value = [];
        mediaIds.value = [];
        uploading.value = 0;
        imageFailed.value = false;
        group.value = props.groupId ?? '';
        startingGroup.value = group.value;
        hidden.value = false;
        revision.value = undefined;
        source.value = null;
        if (!id) {
            if (props.draft) await startFrom(props.draft, current);
            return;
        }
        loading.value = true;
        const idea = await props.load(id);
        if (current !== session) return;
        loading.value = false;
        if (!idea) return;
        title.value = idea.title;
        body.value = idea.body;
        tagIds.value = [...idea.tagIds];
        mediaIds.value = [...idea.mediaIds];
        group.value = idea.groupId ?? '';
        startingGroup.value = group.value;
        hidden.value = idea.visibility === 'private';
        revision.value = idea.revision;
        source.value = idea.sourceUrl;
    },
    { immediate: true },
);

/** Fills a new idea from a draft, and adds the draft's image once the library has a copy. */
async function startFrom(draft: IdeaDraft, current: number) {
    title.value = draft.title.slice(0, 200);
    body.value = draft.body.slice(0, NOTES_MAX);
    source.value = draft.sourceUrl;
    if (!draft.image) return;
    uploading.value++;
    try {
        const image = await draft.image();
        if (current === session && image && !mediaIds.value.includes(image))
            mediaIds.value = [...mediaIds.value, image];
    } catch {
        if (current === session) imageFailed.value = true;
    } finally {
        if (current === session) uploading.value--;
    }
}

// The dialog would focus its first control (the column, or Delete when editing); writing starts at
// the title, once an idea being edited has loaded.
watch(
    () => props.open && !loading.value,
    async (ready) => {
        if (!ready) return;
        await nextTick();
        titleField.value?.$el.focus();
    },
);

/** Keeps focus inside the dialog until the title can take it; the page behind is hidden. */
function holdFocus(event: Event) {
    event.preventDefault();
    (event.target as HTMLElement | null)?.focus();
}

// A tag someone deleted meanwhile leaves the selection, or every save would be refused.
watch(
    () => props.tags,
    (tags) => {
        const known = new Set(tags.map((tag) => tag.id));
        if (tagIds.value.some((id) => !known.has(id))) tagIds.value = tagIds.value.filter((id) => known.has(id));
    },
);

/** Creates a tag for this opening; an answer that arrives after the editor reopened is dropped. */
async function addTag(name: string, color: TagColor) {
    const current = session;
    const id = await props.createTag(name, color);
    return current === session ? id : null;
}

/** Puts the emoji where the cursor is in the notes, and leaves the cursor after it. */
async function insertEmoji(emoji: string) {
    emojiOpen.value = false;
    const field = notes.value?.$el;
    const start = field?.selectionStart ?? body.value.length;
    const end = field?.selectionEnd ?? start;
    const next = body.value.slice(0, start) + emoji + body.value.slice(end);
    // Assigning skips the textarea's maxlength, so the limit is checked here.
    if (next.length > NOTES_MAX) return;
    body.value = next;
    await nextTick();
    field?.focus();
    field?.setSelectionRange(start + emoji.length, start + emoji.length);
}

function submit() {
    if (empty.value || props.busy || loading.value || uploading.value > 0) return;
    const moved = group.value !== startingGroup.value;
    emit('save', {
        title: title.value.trim(),
        body: body.value,
        tagIds: tagIds.value,
        mediaIds: mediaIds.value,
        // A new idea always names its column; an edit only when it moves.
        groupId: !editing.value || moved ? group.value || null : undefined,
        private: hidden.value,
        revision: revision.value,
        sourceUrl: editing.value ? undefined : source.value,
    });
}
</script>

<template>
    <Dialog :open="open" @update:open="emit('update:open', $event)">
        <DialogContent
            class="flex max-h-[92dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-2xl"
            @open-auto-focus="holdFocus"
        >
            <DialogHeader class="flex-row flex-wrap items-center gap-3 border-b px-5 py-3 pr-12">
                <div class="mr-auto">
                    <DialogTitle>{{
                        editing ? t('ideas.editor.editTitle') : t('ideas.editor.createTitle')
                    }}</DialogTitle>
                    <DialogDescription class="sr-only">{{ t('ideas.editor.description') }}</DialogDescription>
                </div>
                <template v-if="!loading">
                    <Field class="w-auto">
                        <FieldLabel :for="ids.group" :text="t('ideas.editor.group')" class="sr-only" />
                        <NativeSelect :id="ids.group" v-model="group" size="sm">
                            <NativeSelectOption
                                v-for="place in destinations"
                                :key="place.id ?? ''"
                                :value="place.id ?? ''"
                            >
                                {{ place.label }}
                            </NativeSelectOption>
                        </NativeSelect>
                    </Field>
                    <TagPicker v-model="tagIds" :create-tag="addTag" :tags="tags" />
                </template>
            </DialogHeader>
            <div :aria-busy="loading" class="grid gap-5 overflow-y-auto px-5 py-4">
                <p v-if="loading" aria-live="polite" class="text-sm text-muted-foreground">
                    {{ t('ideas.editor.loading') }}
                </p>
                <FieldGroup v-else class="gap-5">
                    <Field>
                        <FieldLabel :for="ids.title" :text="t('ideas.editor.title')" />
                        <Input
                            :id="ids.title"
                            ref="titleField"
                            v-model="title"
                            :placeholder="t('ideas.editor.titlePlaceholder')"
                            autocomplete="off"
                            maxlength="200"
                            @keydown.enter.prevent="submit"
                        />
                        <ul
                            v-if="chosenTags.length"
                            :aria-label="t('ideas.editor.tags')"
                            class="flex flex-wrap gap-1.5"
                        >
                            <li v-for="tag in chosenTags" :key="tag.id">
                                <TagBadge :color="tag.color" :name="tag.name" />
                            </li>
                        </ul>
                    </Field>
                    <Field>
                        <FieldLabel :for="ids.body" :text="t('ideas.editor.body')" />
                        <Textarea
                            :id="ids.body"
                            ref="notes"
                            v-model="body"
                            :placeholder="t('ideas.editor.bodyPlaceholder')"
                            class="min-h-48"
                            :maxlength="NOTES_MAX"
                        />
                        <div class="flex items-center gap-2">
                            <Popover v-model:open="emojiOpen">
                                <PopoverTrigger as-child>
                                    <Button size="sm" type="button" variant="ghost">
                                        <Smile data-icon="inline-start" />{{ t('ideas.editor.insertEmoji') }}
                                    </Button>
                                </PopoverTrigger>
                                <PopoverContent align="start" class="w-auto">
                                    <EmojiGrid @pick="insertEmoji" />
                                </PopoverContent>
                            </Popover>
                            <a
                                v-if="sourceHost"
                                :href="source ?? undefined"
                                class="ml-auto text-sm text-muted-foreground underline underline-offset-2"
                                rel="noopener noreferrer"
                                target="_blank"
                            >
                                {{ t('ideas.editor.source', { source: sourceHost }) }}
                            </a>
                        </div>
                    </Field>
                    <FieldSet>
                        <FieldLegend variant="label">{{ t('ideas.editor.images') }}</FieldLegend>
                        <MediaAttachments
                            v-if="mediaIds.length || uploading || !hidden"
                            v-model="mediaIds"
                            v-model:uploading="uploading"
                            :csrf="csrfToken"
                            :editable="!hidden"
                            :invalidate="() => {}"
                            :max="MAX_IMAGES"
                            :path="library"
                            :unsplash="unsplash"
                        />
                        <p v-if="hidden" class="text-sm text-muted-foreground">
                            {{ t('ideas.images.privateUnavailable') }}
                        </p>
                        <p v-if="imageFailed" class="text-sm text-muted-foreground">
                            {{ t('ideas.images.sourceFailed') }}
                        </p>
                    </FieldSet>
                    <Field v-if="!editing" orientation="horizontal">
                        <Checkbox :id="ids.private" v-model="hidden" :disabled="mediaIds.length > 0 || uploading > 0" />
                        <div class="grid gap-1">
                            <FieldLabel :for="ids.private" :text="t('ideas.editor.private')" class="font-normal" />
                            <FieldDescription>
                                {{
                                    mediaIds.length
                                        ? t('ideas.editor.privateWithImages')
                                        : t('ideas.editor.privateHint')
                                }}
                            </FieldDescription>
                        </div>
                    </Field>
                </FieldGroup>
                <Alert v-if="error" variant="destructive">
                    <AlertDescription>{{ error }}</AlertDescription>
                </Alert>
            </div>
            <DialogFooter class="m-0 border-t px-5 py-3 sm:justify-between">
                <Button
                    v-if="editing && canDelete"
                    :aria-label="t('ideas.editor.delete')"
                    :disabled="busy"
                    class="text-destructive hover:text-destructive"
                    size="icon"
                    variant="ghost"
                    @click="confirming = true"
                >
                    <Trash2 />
                </Button>
                <div class="flex gap-2 sm:ml-auto">
                    <Button :disabled="busy" variant="ghost" @click="emit('update:open', false)">
                        {{ t('ideas.editor.cancel') }}
                    </Button>
                    <Button :disabled="busy || loading || uploading > 0 || empty" @click="submit">
                        {{ editing ? t('ideas.editor.save') : t('ideas.editor.create') }}
                    </Button>
                </div>
            </DialogFooter>
        </DialogContent>
    </Dialog>
    <ConfirmActionDialog
        v-model:open="confirming"
        :busy="busy"
        :confirm-label="t('ideas.editor.delete')"
        :description="t('ideas.editor.deleteDescription')"
        :title="t('ideas.editor.deleteTitle')"
        confirm-variant="destructive"
        @confirm="
            confirming = false;
            emit('delete');
        "
    />
</template>
