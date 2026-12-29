<script lang="ts" setup>
import type { ComboboxSeparatorProps } from 'reka-ui';
import { ComboboxSeparator } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<ComboboxSeparatorProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <ComboboxSeparator
        :class="cn('bg-border -mx-1 my-1 h-px', props.class)"
        data-slot="combobox-separator"
        v-bind="delegatedProps"
    >
        <slot />
    </ComboboxSeparator>
</template>
