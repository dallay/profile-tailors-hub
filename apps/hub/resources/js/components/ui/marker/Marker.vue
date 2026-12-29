<script lang="ts" setup>
import type { PrimitiveProps } from 'reka-ui';
import { Primitive } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import type { MarkerVariants } from '.';
import { markerVariants } from '.';
import { cn } from 'cn';

interface Props extends PrimitiveProps {
    variant?: MarkerVariants['variant'];
    class?: HTMLAttributes['class'];
}

const props = withDefaults(defineProps<Props>(), {
    as: 'div',
});
</script>

<template>
    <Primitive
        :as="as"
        :as-child="asChild"
        :class="cn(markerVariants({ variant }), props.class)"
        :data-variant="variant"
        data-slot="marker"
    >
        <slot />
    </Primitive>
</template>
