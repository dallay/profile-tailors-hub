<script lang="ts" setup>
import type { TabsListProps } from 'reka-ui';
import { TabsList } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import type { TabsListVariants } from '.';
import { tabsListVariants } from '.';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        TabsListProps & {
            class?: HTMLAttributes['class'];
            variant?: TabsListVariants['variant'];
        }
    >(),
    {
        variant: 'default',
    },
);

const delegatedProps = reactiveOmit(props, 'class', 'variant');
</script>

<template>
    <TabsList
        :class="cn(tabsListVariants({ variant }), props.class)"
        :data-variant="variant"
        data-slot="tabs-list"
        v-bind="delegatedProps"
    >
        <slot />
    </TabsList>
</template>
