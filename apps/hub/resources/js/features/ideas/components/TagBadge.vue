<script lang="ts" setup>
import type { TagColor } from '@/features/ideas/domain/board';
import { cn } from '@/lib/utils';

defineProps<{ name: string; color: TagColor; class?: string }>();

// Tinted fills with text dark enough for contrast in both themes.
const tones: Record<TagColor, string> = {
    gray: 'bg-muted text-foreground',
    red: 'bg-red-500/15 text-red-800 dark:text-red-200',
    orange: 'bg-orange-500/15 text-orange-800 dark:text-orange-200',
    amber: 'bg-amber-500/20 text-amber-900 dark:text-amber-100',
    green: 'bg-green-500/15 text-green-800 dark:text-green-200',
    teal: 'bg-teal-500/15 text-teal-800 dark:text-teal-200',
    blue: 'bg-blue-500/15 text-blue-800 dark:text-blue-200',
    violet: 'bg-violet-500/15 text-violet-800 dark:text-violet-200',
    pink: 'bg-pink-500/15 text-pink-800 dark:text-pink-200',
};
</script>

<template>
    <span
        :class="
            cn(
                'inline-flex max-w-full items-center truncate rounded-md px-1.5 py-0.5 text-xs font-medium',
                tones[color],
                $props.class,
            )
        "
        >{{ name }}</span
    >
</template>
