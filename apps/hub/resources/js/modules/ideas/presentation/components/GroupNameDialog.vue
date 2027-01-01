<script lang="ts" setup>
import { ref, useId, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';

const props = defineProps<{ open: boolean; title: string; initial: string; busy: boolean; error: string | null }>();
const emit = defineEmits<{ 'update:open': [value: boolean]; save: [name: string] }>();
const { t } = useI18n();
const id = useId();
const name = ref('');

watch(
    () => props.open,
    (open) => {
        if (open) name.value = props.initial;
    },
    { immediate: true },
);

function submit() {
    if (name.value.trim() && !props.busy) emit('save', name.value.trim());
}
</script>

<template>
    <Dialog :open="open" @update:open="emit('update:open', $event)">
        <DialogContent class="sm:max-w-sm">
            <DialogHeader>
                <DialogTitle>{{ title }}</DialogTitle>
                <DialogDescription class="sr-only">{{ t('ideas.groups.nameDescription') }}</DialogDescription>
            </DialogHeader>
            <div class="grid gap-4">
                <Field>
                    <FieldLabel :for="id" :text="t('ideas.groups.name')" />
                    <Input :id="id" v-model="name" autocomplete="off" maxlength="60" @keydown.enter.prevent="submit" />
                </Field>
                <Alert v-if="error" variant="destructive">
                    <AlertDescription>{{ error }}</AlertDescription>
                </Alert>
                <DialogFooter>
                    <Button :disabled="busy" type="button" variant="ghost" @click="emit('update:open', false)">
                        {{ t('ideas.editor.cancel') }}
                    </Button>
                    <Button :disabled="busy || !name.trim()" @click="submit">{{ t('ideas.groups.save') }}</Button>
                </DialogFooter>
            </div>
        </DialogContent>
    </Dialog>
</template>
