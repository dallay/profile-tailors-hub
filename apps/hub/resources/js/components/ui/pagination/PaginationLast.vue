<script lang="ts" setup>
import type { PaginationLastProps } from 'reka-ui';
import { PaginationLast, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { ChevronsRightIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PaginationLastProps & {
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
    <PaginationLast
        :class="cn(buttonVariants({ variant: 'ghost', size }), '', props.class)"
        data-slot="pagination-last"
        v-bind="forwarded"
    >
        <slot>
            <span class="hidden sm:block">Last</span>
            <ChevronsRightIcon data-icon="inline-end" />
        </slot>
    </PaginationLast>
</template>
