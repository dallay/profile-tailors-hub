<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<{
        as?: 'div' | 'h2' | 'h3';
        class?: HTMLAttributes['class'];
    }>(),
    { as: 'div' },
);
</script>

<template>
    <component
        :is="props.as"
        :class="cn('text-sm font-medium tracking-tight cn-font-heading', props.class)"
        data-slot="empty-title"
    >
        <slot />
    </component>
</template>
