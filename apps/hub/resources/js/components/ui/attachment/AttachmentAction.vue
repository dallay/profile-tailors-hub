<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '../button';
import { Button } from '@/components/ui/button';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<{
        class?: HTMLAttributes['class'];
        variant?: ButtonVariants['variant'];
        size?: ButtonVariants['size'];
    }>(),
    {
        variant: 'ghost',
        size: 'icon-xs',
    },
);
</script>

<template>
    <Button :class="cn('', props.class)" :size="size" :variant="variant" data-slot="attachment-action">
        <slot />
    </Button>
</template>
