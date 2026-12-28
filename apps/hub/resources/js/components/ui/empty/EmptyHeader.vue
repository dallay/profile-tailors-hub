<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div :class="cn('gap-2 flex max-w-sm flex-col items-center', props.class)" data-slot="empty-header">
        <slot />
    </div>
</template>
