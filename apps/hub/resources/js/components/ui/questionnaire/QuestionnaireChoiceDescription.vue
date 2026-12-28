<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <span :class="cn('text-muted-foreground', props.class)" data-slot="questionnaire-choice-description">
        <slot />
    </span>
</template>
