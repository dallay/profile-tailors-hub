<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <kbd :class="cn('gap-1 inline-flex items-center', props.class)" data-slot="kbd-group">
        <slot />
    </kbd>
</template>
