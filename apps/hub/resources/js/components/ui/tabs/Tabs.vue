<script lang="ts" setup>
import type { TabsRootEmits, TabsRootProps } from 'reka-ui';
import { TabsRoot, useForwardPropsEmits } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<TabsRootProps & { class?: HTMLAttributes['class'] }>();
const emits = defineEmits<TabsRootEmits>();

const delegatedProps = reactiveOmit(props, 'class');
const forwarded = useForwardPropsEmits(delegatedProps, emits);
</script>

<template>
    <TabsRoot
        v-slot="slotProps"
        :class="cn('gap-2 group/tabs flex data-horizontal:flex-col', props.class)"
        :data-orientation="forwarded.orientation || 'horizontal'"
        data-slot="tabs"
        v-bind="forwarded"
    >
        <slot v-bind="slotProps" />
    </TabsRoot>
</template>
