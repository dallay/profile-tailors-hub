<script lang="ts" setup>
import type { PrimitiveProps } from 'reka-ui';
import { Primitive, useForwardProps } from 'reka-ui';

import { MinusIcon } from '@lucide/vue';

const props = defineProps<PrimitiveProps>();
const forwardedProps = useForwardProps(props);
</script>

<template>
    <Primitive data-slot="pin-input-separator" v-bind="forwardedProps">
        <slot>
            <MinusIcon />
        </slot>
    </Primitive>
</template>
