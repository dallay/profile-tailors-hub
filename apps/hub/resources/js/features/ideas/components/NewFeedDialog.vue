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
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';

const props = defineProps<{ open: boolean; busy: boolean; error: string | null }>();
const emit = defineEmits<{ 'update:open': [value: boolean]; follow: [url: string] }>();
const { t } = useI18n();
const id = useId();
const url = ref('');

watch(
    () => props.open,
    (open) => {
        if (open) url.value = '';
    },
);

function submit() {
    if (!url.value.trim() || props.busy) return;
    emit('follow', url.value.trim());
}
</script>

<template>
    <Dialog :open="open" @update:open="emit('update:open', $event)">
        <DialogContent class="sm:max-w-lg">
            <div class="grid gap-4">
                <DialogHeader>
                    <DialogTitle>{{ t('ideas.feeds.add.title') }}</DialogTitle>
                    <DialogDescription>{{ t('ideas.feeds.add.description') }}</DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <Field>
                        <FieldLabel :for="id" :text="t('ideas.feeds.add.label')" />
                        <Input
                            :id="id"
                            v-model="url"
                            :aria-invalid="error ? true : undefined"
                            :placeholder="t('ideas.feeds.add.placeholder')"
                            autocomplete="url"
                            inputmode="url"
                            maxlength="2048"
                            spellcheck="false"
                            @keydown.enter.prevent="submit"
                        />
                        <FieldDescription>{{ t('ideas.feeds.add.hint') }}</FieldDescription>
                    </Field>
                </FieldGroup>
                <Alert v-if="error" variant="destructive">
                    <AlertDescription>{{ error }}</AlertDescription>
                </Alert>
                <DialogFooter>
                    <Button :disabled="busy" type="button" variant="ghost" @click="emit('update:open', false)">
                        {{ t('ideas.feeds.add.cancel') }}
                    </Button>
                    <Button :disabled="busy || !url.trim()" @click="submit">
                        <Spinner v-if="busy" data-icon="inline-start" />
                        {{ busy ? t('ideas.feeds.add.checking') : t('ideas.feeds.add.submit') }}
                    </Button>
                </DialogFooter>
            </div>
        </DialogContent>
    </Dialog>
</template>
