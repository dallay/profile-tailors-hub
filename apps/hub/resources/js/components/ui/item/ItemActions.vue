<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div :class="cn('gap-2 flex items-center', props.class)" data-slot="item-actions">
        <slot />
    </div>
</template>
