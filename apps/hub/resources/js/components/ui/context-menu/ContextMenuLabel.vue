<script lang="ts" setup>
import type { ContextMenuLabelProps } from 'reka-ui';
import { ContextMenuLabel } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<ContextMenuLabelProps & { class?: HTMLAttributes['class']; inset?: boolean }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <ContextMenuLabel
        :class="cn('text-muted-foreground px-1.5 py-1 text-xs font-medium data-inset:pl-7', props.class)"
        :data-inset="inset ? '' : undefined"
        data-slot="context-menu-label"
        v-bind="delegatedProps"
    >
        <slot />
    </ContextMenuLabel>
</template>
