<script lang="ts" setup>
import { tagTones, type TagColor } from '@/features/ideas/domain/board';
import { cn } from '@/lib/utils';

defineProps<{ name: string; color: TagColor; class?: string }>();
</script>

<template>
    <span
        :class="
            cn(
                'inline-flex max-w-full items-center truncate rounded-md px-1.5 py-0.5 text-xs font-medium',
                tagTones[color],
                $props.class,
            )
        "
        >{{ name }}</span
    >
</template>
