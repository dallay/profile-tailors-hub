<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';

import { MoreHorizontalIcon } from '@lucide/vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <span
        :class="cn('size-5 [&>svg]:size-4 flex items-center justify-center', props.class)"
        aria-hidden="true"
        data-slot="breadcrumb-ellipsis"
        role="presentation"
    >
        <slot>
            <MoreHorizontalIcon />
        </slot>
        <span class="sr-only">More</span>
    </span>
</template>
