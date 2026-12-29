<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';

import { MinusIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { useForwardProps } from 'reka-ui';
import { cn } from 'cn';

const props = defineProps<{ class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
const forwarded = useForwardProps(delegatedProps);
</script>

<template>
    <div
        :class="cn('[&_svg:not([class*=size-])]:size-4 flex items-center', props.class)"
        data-slot="input-otp-separator"
        role="separator"
        v-bind="forwarded"
    >
        <slot>
            <MinusIcon />
        </slot>
    </div>
</template>
