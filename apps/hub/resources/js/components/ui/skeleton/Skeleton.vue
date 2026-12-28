<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

interface SkeletonProps {
    class?: HTMLAttributes['class'];
}

const props = defineProps<SkeletonProps>();
</script>

<template>
    <div :class="cn('bg-muted rounded-md animate-pulse', props.class)" data-slot="skeleton" />
</template>
