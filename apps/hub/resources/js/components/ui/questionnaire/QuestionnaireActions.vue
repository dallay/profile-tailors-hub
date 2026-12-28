<script lang="ts" setup>
import type { PrimitiveProps } from 'reka-ui';
import { Primitive } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PrimitiveProps & {
            class?: HTMLAttributes['class'];
        }
    >(),
    {
        as: 'div',
    },
);
</script>

<template>
    <Primitive
        :as="props.as"
        :as-child="props.asChild"
        :class="
            cn('gap-2 sm:min-h-8 grid min-h-11 w-full grid-cols-[minmax(0,1fr)_auto_auto] items-center', props.class)
        "
        data-slot="questionnaire-actions"
    >
        <slot />
    </Primitive>
</template>
