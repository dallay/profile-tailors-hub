<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<{
        class?: HTMLAttributes['class'];
        variant?: 'legend' | 'label';
    }>(),
    {
        variant: 'legend',
    },
);
</script>

<template>
    <legend
        :class="cn('mb-1.5 font-medium data-[variant=label]:text-sm data-[variant=legend]:text-base', props.class)"
        :data-variant="variant"
        data-slot="field-legend"
    >
        <slot />
    </legend>
</template>
