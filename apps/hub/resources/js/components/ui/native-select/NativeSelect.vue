<script lang="ts" setup>
import type { AcceptableValue } from 'reka-ui';

import { computed, type HTMLAttributes, ref, useAttrs, useId, watch } from 'vue';
import { ChevronDownIcon } from '@lucide/vue';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';
import { useFieldDescribedBy } from '@/components/ui/field';

defineOptions({
    inheritAttrs: false,
});

const props = defineProps<{
    modelValue?: AcceptableValue | AcceptableValue[];
    defaultValue?: AcceptableValue;
    id?: string;
    class?: HTMLAttributes['class'];
    size?: 'sm' | 'default';
}>();

const emit = defineEmits<{
    'update:modelValue': [value: AcceptableValue | AcceptableValue[]];
}>();

type SelectValue = AcceptableValue | AcceptableValue[];
const internalValue = ref<SelectValue>(props.modelValue === undefined ? (props.defaultValue ?? '') : props.modelValue);
const modelValue = computed<SelectValue>({
    get: () => (props.modelValue === undefined ? internalValue.value : props.modelValue),
    set: (value) => {
        internalValue.value = value;
        emit('update:modelValue', value);
    },
});
watch(
    () => props.modelValue,
    (value) => {
        if (value !== undefined) internalValue.value = value;
    },
);

const attrs = useAttrs();
const fallbackId = useId();
const describedBy = useFieldDescribedBy(() => attrs['aria-describedby']);
const delegatedProps = reactiveOmit(props, 'class', 'size', 'modelValue', 'defaultValue', 'id');
</script>

<template>
    <div
        :class="cn('group/native-select relative w-fit has-[select:disabled]:opacity-50', props.class)"
        :data-size="props.size ?? 'default'"
        data-slot="native-select-wrapper"
    >
        <select
            v-bind="{ ...attrs, ...delegatedProps }"
            :id="props.id ?? fallbackId"
            :aria-describedby="describedBy"
            v-model="modelValue"
            data-slot="native-select"
            class="border-input placeholder:text-muted-foreground selection:bg-primary selection:text-primary-foreground dark:bg-input/30 dark:hover:bg-input/50 focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 h-8 w-full min-w-0 appearance-none rounded-lg border bg-transparent py-1 pr-8 pl-2.5 text-sm transition-colors select-none focus-visible:ring-3 aria-invalid:ring-3 data-[size=sm]:h-7 data-[size=sm]:rounded-[min(var(--radius-md),10px)] data-[size=sm]:py-0.5 outline-none disabled:pointer-events-none disabled:cursor-not-allowed"
            :data-size="props.size ?? 'default'"
        >
            <slot />
        </select>
        <ChevronDownIcon
            aria-hidden="true"
            class="text-muted-foreground top-1/2 right-2.5 size-4 -translate-y-1/2 pointer-events-none absolute select-none"
            data-slot="native-select-icon"
        />
    </div>
</template>
