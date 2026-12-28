<script lang="ts" setup>
import type { AccordionItemProps } from 'reka-ui';
import { AccordionItem, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<AccordionItemProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <AccordionItem
        v-slot="slotProps"
        :class="cn('not-last:border-b', props.class)"
        data-slot="accordion-item"
        v-bind="forwardedProps"
    >
        <slot v-bind="slotProps" />
    </AccordionItem>
</template>
