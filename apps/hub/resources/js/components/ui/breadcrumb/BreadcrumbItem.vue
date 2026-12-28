<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <li :class="cn('gap-1 inline-flex items-center', props.class)" data-slot="breadcrumb-item">
        <slot />
    </li>
</template>
