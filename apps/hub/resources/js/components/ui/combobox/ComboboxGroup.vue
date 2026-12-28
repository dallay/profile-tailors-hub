<script lang="ts" setup>
import type { ComboboxGroupProps } from 'reka-ui';
import { ComboboxGroup, ComboboxLabel } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<
    ComboboxGroupProps & {
        class?: HTMLAttributes['class'];
        heading?: string;
    }
>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <ComboboxGroup
        :class="cn('overflow-hidden text-foreground', props.class)"
        data-slot="combobox-group"
        v-bind="delegatedProps"
    >
        <ComboboxLabel v-if="heading" class="text-muted-foreground px-2 py-1.5 text-xs">
            {{ heading }}
        </ComboboxLabel>
        <slot />
    </ComboboxGroup>
</template>
