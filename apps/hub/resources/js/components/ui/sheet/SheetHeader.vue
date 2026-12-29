<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <div :class="cn('gap-0.5 p-4 flex flex-col', props.class)" data-slot="sheet-header">
        <slot />
    </div>
</template>
