<script lang="ts" setup>
import type { DrawerDescriptionProps } from 'reka-ui';
import { DrawerDescription } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<DrawerDescriptionProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <DrawerDescription
        :class="cn('text-muted-foreground text-sm', props.class)"
        data-slot="drawer-description"
        v-bind="delegatedProps"
    >
        <slot />
    </DrawerDescription>
</template>
