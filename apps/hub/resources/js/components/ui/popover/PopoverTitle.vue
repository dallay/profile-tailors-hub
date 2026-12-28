<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div :class="cn('font-medium cn-font-heading', props.class)" data-slot="popover-title">
        <slot />
    </div>
</template>
