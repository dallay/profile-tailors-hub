<script lang="ts" setup>
import type { ComboboxTriggerProps } from 'reka-ui';
import { ComboboxTrigger, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<ComboboxTriggerProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardProps(delegatedProps);
</script>

<template>
    <ComboboxTrigger
        :class="cn('[&_svg:not([class*=size-])]:size-4', props.class)"
        data-slot="combobox-trigger"
        tabindex="0"
        v-bind="forwarded"
    >
        <slot />
    </ComboboxTrigger>
</template>
