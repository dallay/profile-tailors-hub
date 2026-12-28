<script lang="ts" setup>
import type { SelectGroupProps } from 'reka-ui';
import { SelectGroup } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<SelectGroupProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <SelectGroup :class="cn('scroll-my-1 p-1', props.class)" data-slot="select-group" v-bind="delegatedProps">
        <slot />
    </SelectGroup>
</template>
