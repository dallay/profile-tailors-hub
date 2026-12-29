<script lang="ts" setup>
import type { PaginationListProps } from 'reka-ui';
import { PaginationList } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<PaginationListProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <PaginationList
        v-slot="slotProps"
        :class="cn('gap-0.5 flex items-center', props.class)"
        data-slot="pagination-content"
        v-bind="delegatedProps"
    >
        <slot v-bind="slotProps" />
    </PaginationList>
</template>
