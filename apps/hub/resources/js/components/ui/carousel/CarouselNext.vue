<script lang="ts" setup>
import type { WithClassAsProps } from './interface';

import type { ButtonVariants } from '@/components/ui/button';
import { Button } from '@/components/ui/button';
import { ChevronRightIcon } from '@lucide/vue';
import { useCarousel } from './useCarousel';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        {
            variant?: ButtonVariants['variant'];
            size?: ButtonVariants['size'];
        } & WithClassAsProps
    >(),
    {
        variant: 'outline',
        size: 'icon-sm',
    },
);

const { orientation, canScrollNext, scrollNext } = useCarousel();
</script>

<template>
    <Button
        :class="
            cn(
                'rounded-full absolute touch-manipulation',
                orientation === 'horizontal'
                    ? 'inset-y-0 -right-12 my-auto'
                    : '-bottom-12 left-1/2 -translate-x-1/2 rotate-90',
                props.class,
            )
        "
        :disabled="!canScrollNext"
        :size="size"
        :variant="variant"
        data-slot="carousel-next"
        @click="scrollNext"
    >
        <slot>
            <ChevronRightIcon class="cn-rtl-flip" />
            <span class="sr-only">Next slide</span>
        </slot>
    </Button>
</template>
