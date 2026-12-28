<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <ul :class="cn('gap-0 flex w-full min-w-0 flex-col', props.class)" data-sidebar="menu" data-slot="sidebar-menu">
        <slot />
    </ul>
</template>
