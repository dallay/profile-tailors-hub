<script lang="ts" setup>
import type { ComboboxViewportProps } from 'reka-ui';
import { ComboboxViewport, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<ComboboxViewportProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardProps(delegatedProps);
</script>

<template>
    <ComboboxViewport
        :class="
            cn(
                'no-scrollbar max-h-[min(calc(--spacing(72)---spacing(9)),calc(var(--available-height)---spacing(9)))] scroll-py-1 overflow-y-auto p-1 data-empty:p-0',
                props.class,
            )
        "
        data-slot="combobox-viewport"
        v-bind="forwarded"
    >
        <slot />
    </ComboboxViewport>
</template>
