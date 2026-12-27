<script lang="ts" setup>
import type { RangeCalendarCellTriggerProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';
import { RangeCalendarCellTrigger, useForwardProps } from 'reka-ui';
import { buttonVariants } from '@/components/ui/button';

const props = withDefaults(defineProps<RangeCalendarCellTriggerProps & { class?: HTMLAttributes['class'] }>(), {
    as: 'button',
});

const delegatedProps = reactiveOmit(props, 'class');

const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <RangeCalendarCellTrigger
        data-slot="range-calendar-trigger"
        :class="
            cn(
                buttonVariants({ variant: 'ghost' }),
                'h-8 w-8 p-0 font-normal data-[selected]:opacity-100',
                '[&[data-today]:not([data-selected])]:bg-accent [&[data-today]:not([data-selected])]:text-brand-on-primary',
                // Selection Start
                'data-[selection-start]:bg-primary data-[selection-start]:text-brand-on-primary data-[selection-start]:hover:bg-primary data-[selection-start]:hover:text-brand-on-primary data-[selection-start]:focus:bg-primary data-[selection-start]:focus:text-brand-on-primary',
                // Selection End
                'data-[selection-end]:bg-primary data-[selection-end]:text-brand-on-primary data-[selection-end]:hover:bg-primary data-[selection-end]:hover:text-brand-on-primary data-[selection-end]:focus:bg-primary data-[selection-end]:focus:text-brand-on-primary',
                // Outside months
                'data-[outside-view]:text-muted-foreground',
                // Disabled
                'data-[disabled]:text-muted-foreground data-[disabled]:opacity-50',
                // Unavailable
                'data-[unavailable]:text-destructive-foreground data-[unavailable]:line-through',
                props.class,
            )
        "
        v-bind="forwardedProps"
    >
        <slot />
    </RangeCalendarCellTrigger>
</template>
