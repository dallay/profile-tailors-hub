<script lang="ts" setup>
import type { MenubarRootEmits, MenubarRootProps } from 'reka-ui';
import { MenubarRoot, useForwardPropsEmits } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<MenubarRootProps & { class?: HTMLAttributes['class'] }>();
const emits = defineEmits<MenubarRootEmits>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardPropsEmits(delegatedProps, emits);
</script>

<template>
    <MenubarRoot
        v-slot="slotProps"
        :class="cn('h-8 gap-0.5 rounded-lg border p-0.75 flex items-center', props.class)"
        data-slot="menubar"
        v-bind="forwarded"
    >
        <slot v-bind="slotProps" />
    </MenubarRoot>
</template>
