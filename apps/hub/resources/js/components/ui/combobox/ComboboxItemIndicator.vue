<script lang="ts" setup>
import type { ComboboxItemIndicatorProps } from 'reka-ui';
import { ComboboxItemIndicator, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<ComboboxItemIndicatorProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardProps(delegatedProps);
</script>

<template>
    <ComboboxItemIndicator
        :class="cn('pointer-events-none absolute right-2 flex size-4 items-center justify-center', props.class)"
        data-slot="combobox-item-indicator"
        v-bind="forwarded"
    >
        <slot />
    </ComboboxItemIndicator>
</template>
