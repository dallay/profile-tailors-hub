<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div :class="cn('absolute top-2 right-2', props.class)" data-slot="alert-action">
        <slot />
    </div>
</template>
