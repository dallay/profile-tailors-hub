<script setup lang="ts">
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
        data-slot="empty-title"
        :class="cn('text-sm font-medium tracking-tight cn-font-heading', props.class)"
    >
        <slot />
    </component>
</template>
