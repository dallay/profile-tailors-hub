<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div
        :class="cn('gap-0.5 group/field-content flex flex-1 flex-col leading-snug', props.class)"
        data-slot="field-content"
    >
        <slot />
    </div>
</template>
