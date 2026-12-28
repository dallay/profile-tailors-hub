<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div :class="cn('gap-2 flex basis-full items-center justify-between', props.class)" data-slot="item-footer">
        <slot />
    </div>
</template>
