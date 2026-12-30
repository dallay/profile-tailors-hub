<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import type { ButtonVariants } from '@/components/ui/button';

const props = withDefaults(
    defineProps<{
        open: boolean;
        title: string;
        description?: string;
        confirmLabel?: string;
        cancelLabel?: string;
        confirmVariant?: ButtonVariants['variant'];
        busy?: boolean;
        confirmDisabled?: boolean;
        error?: string;
    }>(),
    {
        description: undefined,
        confirmLabel: undefined,
        cancelLabel: undefined,
        confirmVariant: 'default',
        busy: false,
        confirmDisabled: false,
        error: '',
    },
);

const emit = defineEmits<{
    'update:open': [value: boolean];
    confirm: [];
    cancel: [];
}>();

const { t } = useI18n();

function handleCancel() {
    if (props.busy) return;
    emit('cancel');
    emit('update:open', false);
}

function handleEscapeKeyDown(event: KeyboardEvent) {
    if (props.busy) {
        event.preventDefault();
        return;
    }
    emit('cancel');
    emit('update:open', false);
}

function handleConfirm() {
    if (props.busy || props.confirmDisabled) return;
    emit('confirm');
}
</script>

<template>
    <AlertDialog :open="open">
        <AlertDialogContent @escape-key-down="handleEscapeKeyDown">
            <AlertDialogHeader>
                <AlertDialogTitle>{{ title }}</AlertDialogTitle>
                <AlertDialogDescription v-if="description">{{ description }}</AlertDialogDescription>
            </AlertDialogHeader>
            <slot />
            <Alert v-if="error" variant="destructive">
                <AlertDescription>{{ error }}</AlertDescription>
            </Alert>
            <AlertDialogFooter>
                <AlertDialogCancel :disabled="busy" @click="handleCancel">
                    {{ cancelLabel ?? t('common.confirm.cancel') }}
                </AlertDialogCancel>
                <AlertDialogAction :disabled="busy || confirmDisabled" :variant="confirmVariant" @click="handleConfirm">
                    {{ confirmLabel ?? t('common.confirm.confirm') }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
