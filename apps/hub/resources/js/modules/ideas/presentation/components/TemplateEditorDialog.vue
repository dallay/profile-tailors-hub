<script lang="ts" setup>
import { Trash2 } from '@lucide/vue';
import { nextTick, ref, useId, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Textarea } from '@/components/ui/textarea';
import TemplateIconPicker from '@/modules/ideas/presentation/components/TemplateIconPicker.vue';
import type { TemplateInput } from '@/modules/ideas/application/useTemplates';
import type { IdeaTemplate } from '@/modules/ideas/domain/templates';

const props = defineProps<{
    open: boolean;
    /** The template being edited; null writes a new one. */
    template: IdeaTemplate | null;
    busy: boolean;
    error: string | null;
}>();

const emit = defineEmits<{
    'update:open': [value: boolean];
    save: [input: TemplateInput];
    delete: [];
}>();

const { t } = useI18n();
const ids = { title: useId(), description: useId(), body: useId(), visibility: useId() };
const nameField = ref<{ $el: HTMLInputElement } | null>(null);

/** The dialog would focus the icon picker first; writing starts at the name. */
async function focusName(event: Event) {
    event.preventDefault();
    (event.target as HTMLElement | null)?.focus();
    await nextTick();
    nameField.value?.$el.focus();
}
const title = ref('');
const icon = ref<string | null>(null);
const description = ref('');
const body = ref('');
const visibility = ref<'private' | 'workspace'>('workspace');
const revision = ref<number | undefined>();
const confirming = ref(false);
const editing = ref(false);

// Opening fills the form from the template, or empties it for a new one. Only opening does: a
// reload after a failed save hands over a new template object, and must not replace the draft. The
// revision is the one the draft started from, so saving again after a 409 is refused again.
watch(
    () => props.open,
    (open) => {
        if (!open) return;
        editing.value = props.template !== null;
        revision.value = props.template?.revision;
        title.value = props.template?.title ?? '';
        icon.value = props.template?.icon ?? null;
        description.value = props.template?.description ?? '';
        body.value = props.template?.body ?? '';
        visibility.value = props.template?.visibility ?? 'workspace';
    },
    { immediate: true },
);

function submit() {
    if (!title.value.trim() || props.busy) return;
    emit('save', {
        title: title.value.trim(),
        icon: icon.value,
        description: description.value.trim(),
        body: body.value,
        private: visibility.value === 'private',
        revision: revision.value,
    });
}
</script>

<template>
    <Dialog :open="open" @update:open="emit('update:open', $event)">
        <DialogContent
            class="flex max-h-[92dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-xl"
            @open-auto-focus="focusName"
        >
            <DialogHeader class="border-b px-5 py-4 pr-12">
                <DialogTitle>
                    {{ editing ? t('ideas.templates.editor.editTitle') : t('ideas.templates.editor.createTitle') }}
                </DialogTitle>
                <DialogDescription>{{ t('ideas.templates.editor.description') }}</DialogDescription>
            </DialogHeader>
            <div class="grid gap-5 overflow-y-auto px-5 py-4">
                <FieldGroup class="gap-5">
                    <Field>
                        <FieldLabel :for="ids.title" :text="t('ideas.templates.editor.title')" />
                        <ButtonGroup class="w-full">
                            <TemplateIconPicker v-model="icon" />
                            <Input
                                :id="ids.title"
                                ref="nameField"
                                v-model="title"
                                :placeholder="t('ideas.templates.editor.titlePlaceholder')"
                                autocomplete="off"
                                maxlength="120"
                                @keydown.enter.prevent="submit"
                            />
                        </ButtonGroup>
                    </Field>
                    <Field>
                        <FieldLabel :for="ids.description" :text="t('ideas.templates.editor.descriptionLabel')" />
                        <Input
                            :id="ids.description"
                            v-model="description"
                            :placeholder="t('ideas.templates.editor.descriptionPlaceholder')"
                            autocomplete="off"
                            maxlength="200"
                            @keydown.enter.prevent="submit"
                        />
                    </Field>
                    <Field>
                        <FieldLabel :for="ids.body" :text="t('ideas.templates.editor.body')" />
                        <Textarea
                            :id="ids.body"
                            v-model="body"
                            :placeholder="t('ideas.templates.editor.bodyPlaceholder')"
                            class="min-h-48"
                            maxlength="5000"
                        />
                    </Field>
                    <Field>
                        <FieldLabel :for="ids.visibility" :text="t('ideas.templates.editor.visibility')" />
                        <NativeSelect :id="ids.visibility" v-model="visibility" :disabled="editing">
                            <NativeSelectOption value="private">{{ t('ideas.editor.private') }}</NativeSelectOption>
                            <NativeSelectOption value="workspace">
                                {{ t('ideas.templates.editor.workspace') }}
                            </NativeSelectOption>
                        </NativeSelect>
                        <FieldDescription>
                            {{
                                editing
                                    ? t('ideas.templates.editor.visibilityFixed')
                                    : t('ideas.templates.editor.visibilityHint')
                            }}
                        </FieldDescription>
                    </Field>
                </FieldGroup>
                <Alert v-if="error" variant="destructive">
                    <AlertDescription>{{ error }}</AlertDescription>
                </Alert>
            </div>
            <DialogFooter class="m-0 border-t px-5 py-3 sm:justify-between">
                <Button
                    v-if="template?.canDelete"
                    :aria-label="t('ideas.templates.editor.delete')"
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
                    <Button :disabled="busy || !title.trim()" @click="submit">
                        {{ editing ? t('ideas.editor.save') : t('ideas.templates.editor.create') }}
                    </Button>
                </div>
            </DialogFooter>
        </DialogContent>
    </Dialog>
    <ConfirmActionDialog
        v-model:open="confirming"
        :busy="busy"
        :confirm-label="t('ideas.templates.editor.delete')"
        :description="t('ideas.templates.editor.deleteDescription')"
        :title="t('ideas.templates.editor.deleteTitle')"
        confirm-variant="destructive"
        @confirm="
            confirming = false;
            emit('delete');
        "
    />
</template>
