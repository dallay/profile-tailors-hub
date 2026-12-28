<script lang="ts" setup>
import type { SliderRootEmits, SliderRootProps } from 'reka-ui';
import { SliderRange, SliderRoot, SliderThumb, SliderTrack, useForwardPropsEmits } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = defineProps<SliderRootProps & { class?: HTMLAttributes['class'] }>();
const emits = defineEmits<SliderRootEmits>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardPropsEmits(delegatedProps, emits);
</script>

<template>
    <SliderRoot
        v-slot="{ modelValue }"
        :class="
            cn(
                'data-vertical:min-h-40 relative flex w-full touch-none items-center select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:w-auto data-vertical:flex-col',
                props.class,
            )
        "
        :data-vertical="props.orientation === 'vertical' ? '' : undefined"
        data-slot="slider"
        v-bind="forwarded"
    >
        <SliderTrack
            :data-horizontal="props.orientation !== 'vertical' ? '' : undefined"
            :data-vertical="props.orientation === 'vertical' ? '' : undefined"
            class="bg-muted rounded-full data-horizontal:h-1 data-vertical:w-1 relative grow overflow-hidden data-horizontal:w-full data-vertical:h-full"
            data-slot="slider-track"
        >
            <SliderRange
                :data-horizontal="props.orientation !== 'vertical' ? '' : undefined"
                :data-vertical="props.orientation === 'vertical' ? '' : undefined"
                class="bg-primary absolute select-none data-horizontal:h-full data-vertical:w-full"
                data-slot="slider-range"
            />
        </SliderTrack>

        <SliderThumb
            v-for="(_, key) in modelValue"
            :key="key"
            :data-vertical="props.orientation === 'vertical' ? '' : undefined"
            class="border-ring ring-ring/50 relative size-3 rounded-full border bg-white transition-[color,box-shadow] after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 block shrink-0 select-none disabled:pointer-events-none disabled:opacity-50"
            data-slot="slider-thumb"
        />
    </SliderRoot>
</template>
