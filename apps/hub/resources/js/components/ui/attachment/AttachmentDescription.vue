<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <span
        :class="
            cn(
                'mt-0.5 text-xs block min-w-0 truncate text-muted-foreground group-data-[state=error]/attachment:text-brand-destructive-text/80',
                'max-w-full',
                props.class,
            )
        "
        data-slot="attachment-description"
    >
        <slot />
    </span>
</template>
