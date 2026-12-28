<script lang="ts" setup>
import type { DropdownMenuSubTriggerProps } from 'reka-ui';
import { DropdownMenuSubTrigger, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import { ChevronRightIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<DropdownMenuSubTriggerProps & { class?: HTMLAttributes['class']; inset?: boolean }>();

const delegatedProps = reactiveOmit(props, 'class', 'inset');
const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <DropdownMenuSubTrigger
        :class="
            cn(
                'focus:bg-accent focus:text-brand-on-primary data-[state=open]:bg-accent data-[state=open]:text-brand-on-primary not-data-[variant=destructive]:focus:**:text-brand-on-primary gap-1.5 rounded-md px-1.5 py-1 text-sm data-inset:pl-7 [&_svg:not([class*=size-])]:size-4 flex cursor-default items-center outline-hidden select-none [&_svg]:pointer-events-none [&_svg]:shrink-0',
                props.class,
            )
        "
        :data-inset="inset ? '' : undefined"
        data-slot="dropdown-menu-sub-trigger"
        v-bind="forwardedProps"
    >
        <slot />
        <ChevronRightIcon class="cn-rtl-flip ml-auto" />
    </DropdownMenuSubTrigger>
</template>
