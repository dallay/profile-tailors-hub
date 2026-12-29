<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

interface Props {
    class?: HTMLAttributes['class'];
}

const props = defineProps<Props>();
</script>

<template>
    <span
        :class="cn('size-4 [&_svg:not([class*=\'size-\'])]:size-4 shrink-0', props.class)"
        aria-hidden="true"
        data-slot="marker-icon"
    >
        <slot />
    </span>
</template>
