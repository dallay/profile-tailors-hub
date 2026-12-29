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
        :class="
            cn(
                'group-data-[variant=separator]/marker:flex-none group-data-[variant=separator]/marker:text-center *:[a]:hover:text-foreground *:[a]:underline *:[a]:underline-offset-3 min-w-0 wrap-break-word',
                props.class,
            )
        "
        data-slot="marker-content"
    >
        <slot />
    </span>
</template>
