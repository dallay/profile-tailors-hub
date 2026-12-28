<script lang="ts" setup>
import type { ComboboxInputEmits, ComboboxInputProps } from 'reka-ui';
import { ComboboxInput, useForwardPropsEmits } from 'reka-ui';

import type { HTMLAttributes } from 'vue';
import { SearchIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { InputGroup, InputGroupAddon } from '@/components/ui/input-group';
import { cn } from 'cn';

defineOptions({
    inheritAttrs: false,
});

const props = defineProps<
    ComboboxInputProps & {
        class?: HTMLAttributes['class'];
    }
>();

const emits = defineEmits<ComboboxInputEmits>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardPropsEmits(delegatedProps, emits);
</script>

<template>
    <InputGroup class="w-auto">
        <InputGroupAddon decorative>
            <SearchIcon class="size-4 shrink-0 opacity-50" />
        </InputGroupAddon>
        <ComboboxInput
            :class="cn('flex-1 outline-hidden disabled:cursor-not-allowed disabled:opacity-50', props.class)"
            data-slot="combobox-input"
            v-bind="{ ...$attrs, ...forwarded }"
        />
    </InputGroup>
</template>
