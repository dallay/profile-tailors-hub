<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { ErrorMessage } from 'vee-validate';
import { useFormField } from './useFormField';
import { cn } from 'cn';
import { toValue } from 'vue';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const { name, formMessageId } = useFormField();
</script>

<template>
    <ErrorMessage
        :id="formMessageId"
        :class="cn('text-brand-destructive-text text-sm', props.class)"
        :name="toValue(name)"
        as="p"
        data-slot="form-message"
    />
</template>
