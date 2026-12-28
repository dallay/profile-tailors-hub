<script lang="ts" setup>
import type { PaginationFirstProps } from 'reka-ui';
import { PaginationFirst, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { ChevronsLeftIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PaginationFirstProps & {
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
    <PaginationFirst
        :class="cn(buttonVariants({ variant: 'ghost', size }), '', props.class)"
        data-slot="pagination-first"
        v-bind="forwarded"
    >
        <slot>
            <ChevronsLeftIcon data-icon="inline-start" />
            <span class="hidden sm:block">First</span>
        </slot>
    </PaginationFirst>
</template>
