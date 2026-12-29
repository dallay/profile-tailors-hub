<script lang="ts" setup>
import type { WithClassAsProps } from './interface';
import { useCarousel } from './useCarousel';
import { cn } from 'cn';

const props = defineProps<WithClassAsProps>();

const { orientation } = useCarousel();
</script>

<template>
    <div
        :class="cn('min-w-0 shrink-0 grow-0 basis-full', orientation === 'horizontal' ? 'pl-4' : 'pt-4', props.class)"
        aria-roledescription="slide"
        data-slot="carousel-item"
        role="group"
    >
        <slot />
    </div>
</template>
