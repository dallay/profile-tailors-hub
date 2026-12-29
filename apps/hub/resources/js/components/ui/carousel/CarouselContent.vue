<script lang="ts" setup>
import type { WithClassAsProps } from './interface';
import { useCarousel } from './useCarousel';
import { cn } from 'cn';

defineOptions({
    inheritAttrs: false,
});

const props = defineProps<WithClassAsProps>();

const { carouselRef, orientation } = useCarousel();
</script>

<template>
    <div ref="carouselRef" class="overflow-hidden" data-slot="carousel-content">
        <div
            :class="cn('flex', orientation === 'horizontal' ? '-ml-4' : '-mt-4 flex-col', props.class)"
            v-bind="$attrs"
        >
            <slot />
        </div>
    </div>
</template>
