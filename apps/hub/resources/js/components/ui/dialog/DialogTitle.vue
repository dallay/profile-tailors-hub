<script lang="ts" setup>
import type { DialogTitleProps } from 'reka-ui';
import { DialogTitle, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<DialogTitleProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <DialogTitle
        :class="cn('text-base leading-none font-medium cn-font-heading', props.class)"
        data-slot="dialog-title"
        v-bind="forwardedProps"
    >
        <slot />
    </DialogTitle>
</template>
