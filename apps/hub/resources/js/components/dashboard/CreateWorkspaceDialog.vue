<script lang="ts" setup>
import { router } from '@inertiajs/vue3';
import { ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input as TextInput } from '@/components/ui/input';
import { message, post } from '@/lib/workspace-requests';

const { t } = useI18n();
const props = defineProps<{ csrfToken: string; inputId: string }>();
const open = defineModel<boolean>('open', { required: true });
const name = ref('');
const error = ref('');
const busy = ref(false);

watch(open, (value) => {
    if (value) {
        name.value = '';
        error.value = '';
    }
});

async function create() {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        const { next } = await post('/workspaces', { name: name.value }, props.csrfToken);
        open.value = false;
        if (next) router.visit(next);
    } catch (reason) {
        error.value = message(reason);
    } finally {
        busy.value = false;
    }
}
</script>

<template>
    <Dialog v-model:open="open">
        <slot />
        <DialogContent>
            <DialogHeader>
                <DialogTitle>{{ t('workspaces.create.title') }}</DialogTitle>
                <DialogDescription>{{ t('workspaces.create.description') }} </DialogDescription>
            </DialogHeader>
            <form class="flex flex-col gap-5" @submit.prevent="create">
                <Field :data-invalid="Boolean(error)">
                    <FieldLabel :for="inputId" :text="t('workspaces.create.name')" />
                    <TextInput :id="inputId" v-model="name" :aria-invalid="Boolean(error)" :maxlength="120" required />
                    <FieldError v-if="error" role="alert">{{ error }}</FieldError>
                </Field>
                <DialogFooter>
                    <Button :disabled="busy">{{ t('workspaces.create.submit') }} </Button>
                </DialogFooter>
            </form>
        </DialogContent>
    </Dialog>
</template>
