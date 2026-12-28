<script lang="ts" setup>
import type { MenubarLabelProps } from 'reka-ui';
import { MenubarLabel } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<MenubarLabelProps & { class?: HTMLAttributes['class']; inset?: boolean }>();
const delegatedProps = reactiveOmit(props, 'class', 'inset');
</script>

<template>
    <MenubarLabel
        :class="cn('px-1.5 py-1 text-sm font-medium data-inset:pl-7', props.class)"
        :data-inset="inset ? '' : undefined"
        data-slot="menubar-label"
        v-bind="delegatedProps"
    >
        <slot />
    </MenubarLabel>
</template>
