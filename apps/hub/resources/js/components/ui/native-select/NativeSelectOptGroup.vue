<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <optgroup :class="cn('bg-[Canvas] text-[CanvasText]', props.class)" data-slot="native-select-optgroup">
        <slot />
    </optgroup>
</template>
