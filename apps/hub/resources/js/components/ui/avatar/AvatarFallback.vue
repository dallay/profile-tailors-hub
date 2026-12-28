<script lang="ts" setup>
import type { AvatarFallbackProps } from 'reka-ui';
import { AvatarFallback } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<AvatarFallbackProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <AvatarFallback
        :class="
            cn(
                'bg-muted text-brand-muted-text rounded-full flex size-full items-center justify-center text-sm group-data-[size=sm]/avatar:text-xs',
                props.class,
            )
        "
        data-slot="avatar-fallback"
        v-bind="delegatedProps"
    >
        <slot />
    </AvatarFallback>
</template>
