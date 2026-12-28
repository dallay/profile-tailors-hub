<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <div :class="cn('gap-2 p-4 mt-auto flex flex-col', props.class)" data-slot="sheet-footer">
        <slot />
    </div>
</template>
