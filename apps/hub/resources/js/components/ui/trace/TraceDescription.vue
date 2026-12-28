<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <span :class="cn('shrink-0 text-muted-foreground/70 tabular-nums', props.class)" data-slot="trace-description">
        <slot />
    </span>
</template>
