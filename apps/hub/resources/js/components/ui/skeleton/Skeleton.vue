<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';

interface SkeletonProps {
    class?: HTMLAttributes['class'];
}

const props = defineProps<SkeletonProps>();
</script>

<template>
    <div :class="cn('bg-muted rounded-md animate-pulse', props.class)" data-slot="skeleton" />
</template>
