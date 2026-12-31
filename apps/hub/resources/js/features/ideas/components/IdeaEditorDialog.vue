<script lang="ts" setup>
import { Plus, Trash2 } from '@lucide/vue';
import { computed, ref, useId, watch } from 'vue';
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
import { Textarea } from '@/components/ui/textarea';
import TagBadge from '@/features/ideas/components/TagBadge.vue';
import type { IdeaDetail, IdeaInput } from '@/features/ideas/composables/useIdeaBoard';
import { tagColors, type IdeaTag, type TagColor } from '@/features/ideas/domain/board';
import { cn } from '@/lib/utils';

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
    load: (id: string) => Promise<IdeaDetail | null>;
    createTag: (name: string, color: TagColor) => Promise<string | null>;
}>();

const emit = defineEmits<{
    'update:open': [value: boolean];
    save: [input: IdeaInput];
    delete: [];
}>();

const { t } = useI18n();
const ids = { title: useId(), body: useId(), group: useId(), private: useId(), tag: useId(), color: useId() };

const loading = ref(false);
const title = ref('');
const body = ref('');
const tagIds = ref<string[]>([]);
const group = ref<string>('');
const hidden = ref(false);
const revision = ref<number | undefined>();
const source = ref<string | null>(null);
const newTag = ref('');
const newColor = ref<TagColor>('blue');
const confirming = ref(false);

const editing = computed(() => props.ideaId !== null);
const empty = computed(() => !title.value.trim() && !body.value.trim());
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
        group.value = props.groupId ?? '';
        hidden.value = false;
        revision.value = undefined;
        source.value = null;
        newTag.value = '';
        if (!id) return;
        loading.value = true;
        const idea = await props.load(id);
        if (current !== session) return;
        loading.value = false;
        if (!idea) return;
        title.value = idea.title;
        body.value = idea.body;
        tagIds.value = [...idea.tagIds];
        revision.value = idea.revision;
        source.value = idea.sourceUrl;
    },
    { immediate: true },
);

// A tag someone deleted meanwhile leaves the selection, or every save would be refused.
watch(
    () => props.tags,
    (tags) => {
        const known = new Set(tags.map((tag) => tag.id));
        if (tagIds.value.some((id) => !known.has(id))) tagIds.value = tagIds.value.filter((id) => known.has(id));
    },
);

function toggle(id: string) {
    tagIds.value = tagIds.value.includes(id) ? tagIds.value.filter((tag) => tag !== id) : [...tagIds.value, id];
}

async function addTag() {
    const name = newTag.value.trim();
    if (!name) return;
    const current = session;
    const id = await props.createTag(name, newColor.value);
    if (!id || current !== session) return;
    tagIds.value = [...tagIds.value, id];
    newTag.value = '';
}

function submit() {
    if (empty.value || props.busy || loading.value) return;
    emit('save', {
        title: title.value.trim(),
        body: body.value,
        tagIds: tagIds.value,
        groupId: group.value || null,
        private: hidden.value,
        revision: revision.value,
    });
}
</script>

<template>
    <Dialog :open="open" @update:open="emit('update:open', $event)">
        <DialogContent class="flex max-h-[92dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-xl">
            <DialogHeader class="border-b px-5 py-4 pr-12">
                <DialogTitle>{{ editing ? t('ideas.editor.editTitle') : t('ideas.editor.createTitle') }}</DialogTitle>
                <DialogDescription>{{ t('ideas.editor.description') }}</DialogDescription>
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
                            v-model="title"
                            :placeholder="t('ideas.editor.titlePlaceholder')"
                            autocomplete="off"
                            maxlength="200"
                            @keydown.enter.prevent="submit"
                        />
                    </Field>
                    <Field>
                        <FieldLabel :for="ids.body" :text="t('ideas.editor.body')" />
                        <Textarea
                            :id="ids.body"
                            v-model="body"
                            :placeholder="t('ideas.editor.bodyPlaceholder')"
                            class="min-h-40"
                            maxlength="20000"
                        />
                        <FieldDescription v-if="sourceHost">
                            <a
                                :href="source ?? undefined"
                                class="underline underline-offset-2"
                                rel="noopener noreferrer"
                                target="_blank"
                            >
                                {{ t('ideas.editor.source', { source: sourceHost }) }}
                            </a>
                        </FieldDescription>
                    </Field>
                    <FieldSet>
                        <FieldLegend variant="label">{{ t('ideas.editor.tags') }}</FieldLegend>
                        <div v-if="tags.length" class="flex flex-wrap gap-1.5">
                            <button
                                v-for="tag in tags"
                                :key="tag.id"
                                :aria-pressed="tagIds.includes(tag.id)"
                                :class="
                                    cn(
                                        'rounded-md ring-offset-background focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
                                        tagIds.includes(tag.id) && 'ring-2 ring-primary ring-offset-1',
                                        !tagIds.includes(tag.id) && 'opacity-60 hover:opacity-100',
                                    )
                                "
                                type="button"
                                @click="toggle(tag.id)"
                            >
                                <TagBadge :color="tag.color" :name="tag.name" />
                            </button>
                        </div>
                        <div class="flex flex-wrap items-end gap-2">
                            <Field class="min-w-40 flex-1">
                                <FieldLabel :for="ids.tag" :text="t('ideas.editor.newTag')" class="sr-only" />
                                <Input
                                    :id="ids.tag"
                                    v-model="newTag"
                                    :placeholder="t('ideas.editor.newTag')"
                                    maxlength="40"
                                    @keydown.enter.prevent="addTag"
                                />
                            </Field>
                            <Field class="w-36">
                                <FieldLabel :for="ids.color" :text="t('ideas.editor.tagColor')" class="sr-only" />
                                <NativeSelect :id="ids.color" v-model="newColor">
                                    <NativeSelectOption v-for="color in tagColors" :key="color" :value="color">
                                        {{ t(`ideas.colors.${color}`) }}
                                    </NativeSelectOption>
                                </NativeSelect>
                            </Field>
                            <Button :disabled="!newTag.trim()" type="button" variant="outline" @click="addTag">
                                <Plus data-icon="inline-start" />{{ t('ideas.editor.addTag') }}
                            </Button>
                        </div>
                    </FieldSet>
                    <template v-if="!editing">
                        <Field>
                            <FieldLabel :for="ids.group" :text="t('ideas.editor.group')" />
                            <NativeSelect :id="ids.group" v-model="group">
                                <NativeSelectOption
                                    v-for="place in destinations"
                                    :key="place.id ?? ''"
                                    :value="place.id ?? ''"
                                >
                                    {{ place.label }}
                                </NativeSelectOption>
                            </NativeSelect>
                        </Field>
                        <Field orientation="horizontal">
                            <Checkbox :id="ids.private" v-model="hidden" />
                            <div class="grid gap-1">
                                <FieldLabel :for="ids.private" :text="t('ideas.editor.private')" class="font-normal" />
                                <FieldDescription>{{ t('ideas.editor.privateHint') }}</FieldDescription>
                            </div>
                        </Field>
                    </template>
                </FieldGroup>
                <Alert v-if="error" variant="destructive">
                    <AlertDescription>{{ error }}</AlertDescription>
                </Alert>
            </div>
            <DialogFooter class="border-t px-5 py-3 sm:justify-between">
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
                    <Button :disabled="busy || loading || empty" @click="submit">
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
