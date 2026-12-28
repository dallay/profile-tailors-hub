<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div :class="cn('gap-2 p-2 flex flex-col', props.class)" data-sidebar="header" data-slot="sidebar-header">
        <slot />
    </div>
</template>
