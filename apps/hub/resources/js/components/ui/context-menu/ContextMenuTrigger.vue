<script lang="ts" setup>
import type { ContextMenuTriggerProps } from 'reka-ui';
import { ContextMenuTrigger, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<ContextMenuTriggerProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <ContextMenuTrigger
        :class="cn('select-none', props.class)"
        data-slot="context-menu-trigger"
        v-bind="forwardedProps"
    >
        <slot />
    </ContextMenuTrigger>
</template>
