<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref, watch } from 'vue';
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
import { t } from '@/lib/locale';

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
                <DialogTitle>{{ t('Create workspace', 'Crear espacio de trabajo') }}</DialogTitle>
                <DialogDescription>{{
                    t('Start a new workspace for your team.', 'Crea un espacio de trabajo para tu equipo.')
                }}</DialogDescription>
            </DialogHeader>
            <form class="flex flex-col gap-5" @submit.prevent="create">
                <Field :data-invalid="Boolean(error)">
                    <FieldLabel :for="inputId" :text="t('New workspace name', 'Nombre del espacio')" />
                    <TextInput :id="inputId" v-model="name" required :maxlength="120" :aria-invalid="Boolean(error)" />
                    <FieldError v-if="error" role="alert">{{ error }}</FieldError>
                </Field>
                <DialogFooter
                    ><Button :disabled="busy">{{
                        t('Create workspace', 'Crear espacio de trabajo')
                    }}</Button></DialogFooter
                >
            </form>
        </DialogContent>
    </Dialog>
</template>
