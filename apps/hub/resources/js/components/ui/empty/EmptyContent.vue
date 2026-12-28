<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div
        :class="cn('gap-2.5 text-sm flex w-full max-w-sm min-w-0 flex-col items-center text-balance', props.class)"
        data-slot="empty-content"
    >
        <slot />
    </div>
</template>
