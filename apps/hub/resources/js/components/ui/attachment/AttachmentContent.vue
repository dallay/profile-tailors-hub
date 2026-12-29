<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div
        :class="
            cn('leading-tight group-data-[orientation=vertical]/attachment:px-1 max-w-full min-w-0 flex-1', props.class)
        "
        data-slot="attachment-content"
        v-bind="props"
    >
        <slot />
    </div>
</template>
