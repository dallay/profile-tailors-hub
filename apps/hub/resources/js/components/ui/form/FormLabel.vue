<script lang="ts" setup>
import type { LabelProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { Label } from '@/components/ui/label';
import { useFormField } from './useFormField';
import { cn } from 'cn';

const props = defineProps<LabelProps & { class?: HTMLAttributes['class'] }>();

const { error, formItemId } = useFormField();
</script>

<template>
    <Label
        :class="cn('data-[error=true]:text-brand-destructive-text', props.class)"
        :data-error="!!error"
        :for="formItemId"
        data-slot="form-label"
    >
        <slot />
    </Label>
</template>
