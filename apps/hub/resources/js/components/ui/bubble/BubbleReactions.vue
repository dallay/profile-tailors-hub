<script lang="ts" setup>
import type { PrimitiveProps } from 'reka-ui';
import { Primitive } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import type { BubbleReactionsVariants } from '.';
import { bubbleReactionsVariants } from '.';
import { cn } from 'cn';

interface Props extends PrimitiveProps {
    side?: BubbleReactionsVariants['side'];
    align?: BubbleReactionsVariants['align'];
    class?: HTMLAttributes['class'];
}

const props = withDefaults(defineProps<Props>(), {
    side: 'bottom',
    align: 'end',
    as: 'div',
});
</script>

<template>
    <Primitive
        :as="as"
        :as-child="asChild"
        :class="cn(bubbleReactionsVariants({ side, align }), props.class)"
        :data-align="align"
        :data-side="side"
        data-slot="bubble-reactions"
    >
        <slot />
    </Primitive>
</template>
