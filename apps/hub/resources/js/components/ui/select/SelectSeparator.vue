<script lang="ts" setup>
import type { SelectSeparatorProps } from 'reka-ui';
import { SelectSeparator } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<SelectSeparatorProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <SelectSeparator
        :class="cn('bg-border -mx-1 my-1 h-px pointer-events-none', props.class)"
        data-slot="select-separator"
        v-bind="delegatedProps"
    />
</template>
