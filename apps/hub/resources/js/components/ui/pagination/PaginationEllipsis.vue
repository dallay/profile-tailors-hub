<script lang="ts" setup>
import type { PaginationEllipsisProps } from 'reka-ui';
import { PaginationEllipsis } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import { MoreHorizontalIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<PaginationEllipsisProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <PaginationEllipsis
        :class="cn('size-8 [&_svg:not([class*=size-])]:size-4 flex items-center justify-center', props.class)"
        data-slot="pagination-ellipsis"
        v-bind="delegatedProps"
    >
        <slot>
            <MoreHorizontalIcon />
            <span class="sr-only">More pages</span>
        </slot>
    </PaginationEllipsis>
</template>
