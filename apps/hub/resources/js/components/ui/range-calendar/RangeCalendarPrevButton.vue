<script lang="ts" setup>
import type { RangeCalendarPrevProps } from 'reka-ui';
import { RangeCalendarPrev, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import { ChevronLeftIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { buttonVariants } from '@/components/ui/button';
import { cn } from 'cn';

const props = defineProps<RangeCalendarPrevProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <RangeCalendarPrev
        :class="
            cn(
                buttonVariants({ variant: 'outline' }),
                'absolute left-1',
                'size-7 bg-transparent p-0 opacity-50 hover:opacity-100',
                props.class,
            )
        "
        data-slot="range-calendar-prev-button"
        v-bind="forwardedProps"
    >
        <slot>
            <ChevronLeftIcon class="size-4" />
        </slot>
    </RangeCalendarPrev>
</template>
