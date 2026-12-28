<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<{
        href?: string;
        size?: ButtonVariants['size'];
        isActive?: boolean;
        class?: HTMLAttributes['class'];
    }>(),
    {
        size: 'icon',
        isActive: false,
    },
);
</script>

<template>
    <a
        :aria-current="isActive ? 'page' : undefined"
        :class="
            cn(
                buttonVariants({
                    variant: isActive ? 'outline' : 'ghost',
                    size,
                }),
                '',
                props.class,
            )
        "
        :data-active="isActive ? '' : undefined"
        :href="href"
        data-slot="pagination-link"
    >
        <slot />
    </a>
</template>
