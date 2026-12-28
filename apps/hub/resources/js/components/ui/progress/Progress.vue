<script lang="ts" setup>
import type { ProgressRootProps } from 'reka-ui';
import { ProgressIndicator, ProgressRoot } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(defineProps<ProgressRootProps & { class?: HTMLAttributes['class'] }>(), {
    modelValue: 0,
});

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <ProgressRoot
        :class="cn('bg-muted h-1 rounded-full relative flex w-full items-center overflow-x-hidden', props.class)"
        data-slot="progress"
        v-bind="delegatedProps"
    >
        <ProgressIndicator
            :style="`transform: translateX(-${100 - (props.modelValue ?? 0)}%);`"
            class="bg-primary size-full flex-1 transition-all"
            data-slot="progress-indicator"
        />
    </ProgressRoot>
</template>
