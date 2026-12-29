<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <nav :class="cn('', props.class)" aria-label="breadcrumb" data-slot="breadcrumb">
        <slot />
    </nav>
</template>
