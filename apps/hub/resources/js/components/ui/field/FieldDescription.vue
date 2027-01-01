<script lang="ts" setup>
import { computed, type HTMLAttributes, inject, watchEffect } from 'vue';
import { cn } from 'cn';
import { FIELD_CONTEXT_KEY } from './context';

const props = defineProps<{
    id?: string;
    class?: HTMLAttributes['class'];
}>();

const fieldContext = inject(FIELD_CONTEXT_KEY, null);
const resolvedId = computed(() => props.id ?? fieldContext?.descriptionId);

watchEffect((onCleanup) => {
    if (!fieldContext || !resolvedId.value) return;
    const id = resolvedId.value;
    fieldContext.registerDescription(id);
    onCleanup(() => {
        fieldContext.unregisterDescription(id);
    });
});
</script>

<template>
    <p
        :id="resolvedId"
        :class="
            cn(
                'text-muted-foreground text-left text-sm [[data-variant=legend]+&]:-mt-1.5 leading-normal font-normal group-has-data-horizontal/field:text-balance',
                'last:mt-0 nth-last-2:-mt-1',
                '[&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary',
                props.class,
            )
        "
        data-slot="field-description"
    >
        <slot />
    </p>
</template>
