<script lang="ts" setup>
import type { NavigationMenuTriggerProps } from 'reka-ui';
import { NavigationMenuTrigger, useForwardProps } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import { ChevronDownIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { navigationMenuTriggerStyle } from '.';
import { cn } from 'cn';

const props = defineProps<NavigationMenuTriggerProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <NavigationMenuTrigger
        :class="cn(navigationMenuTriggerStyle(), 'group', props.class)"
        data-slot="navigation-menu-trigger"
        v-bind="forwardedProps"
    >
        <slot />
        <ChevronDownIcon
            aria-hidden="true"
            class="relative top-px ml-1 size-3 transition duration-300 group-data-[state=open]/navigation-menu-trigger:rotate-180 group-data-popup-open/navigation-menu-trigger:rotate-180"
        />
    </NavigationMenuTrigger>
</template>
