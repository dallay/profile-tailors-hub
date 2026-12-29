<script lang="ts" setup>
import type { PaginationPrevProps } from 'reka-ui';
import { PaginationPrev, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { ChevronLeftIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PaginationPrevProps & {
            size?: ButtonVariants['size'];
            class?: HTMLAttributes['class'];
        }
    >(),
    {
        size: 'default',
    },
);

const delegatedProps = reactiveOmit(props, 'class', 'size');
const forwarded = useForwardProps(delegatedProps);
</script>

<template>
    <PaginationPrev
        :class="cn(buttonVariants({ variant: 'ghost', size }), 'pl-1.5!', props.class)"
        data-slot="pagination-previous"
        v-bind="forwarded"
    >
        <slot>
            <ChevronLeftIcon class="cn-rtl-flip" data-icon="inline-start" />
            <span class="hidden sm:block">Previous</span>
        </slot>
    </PaginationPrev>
</template>
