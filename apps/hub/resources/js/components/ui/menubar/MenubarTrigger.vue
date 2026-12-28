<script lang="ts" setup>
import type { MenubarTriggerProps } from 'reka-ui';
import { MenubarTrigger, useForwardProps } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<MenubarTriggerProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');

const forwardedProps = useForwardProps(delegatedProps);
</script>

<template>
    <MenubarTrigger
        :class="
            cn(
                'hover:bg-muted aria-expanded:bg-muted rounded-sm px-1.5 py-0.5 text-sm font-medium flex items-center outline-hidden select-none',
                props.class,
            )
        "
        data-slot="menubar-trigger"
        v-bind="forwardedProps"
    >
        <slot />
    </MenubarTrigger>
</template>
