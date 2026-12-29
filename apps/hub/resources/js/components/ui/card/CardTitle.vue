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
        :class="cn('text-base leading-snug font-medium group-data-[size=sm]/card:text-sm font-heading', props.class)"
        data-slot="card-title"
    >
        <slot />
    </component>
</template>
