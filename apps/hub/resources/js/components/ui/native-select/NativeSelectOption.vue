<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <option :class="cn('bg-[Canvas] text-[CanvasText]', props.class)" data-slot="native-select-option">
        <slot />
    </option>
</template>
