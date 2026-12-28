<script lang="ts" setup>
import type { PaginationNextProps } from 'reka-ui';
import { PaginationNext, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { ChevronRightIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PaginationNextProps & {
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
    <PaginationNext
        :class="cn(buttonVariants({ variant: 'ghost', size }), 'pr-1.5!', props.class)"
        data-slot="pagination-next"
        v-bind="forwarded"
    >
        <slot>
            <span class="hidden sm:block">Next</span>
            <ChevronRightIcon class="cn-rtl-flip" data-icon="inline-end" />
        </slot>
    </PaginationNext>
</template>
