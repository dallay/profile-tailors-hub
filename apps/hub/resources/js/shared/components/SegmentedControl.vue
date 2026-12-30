<script lang="ts" setup generic="T extends string">
import type { Component } from 'vue';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

export type SegmentedOption<V extends string = string> = { value: V; label: string; icon?: Component };

defineProps<{
    /** The accessible name of the group. */
    label: string;
    options: readonly SegmentedOption<T>[];
    modelValue: T;
}>();

// Every press is reported, the current one too: a caller may treat it as "show this again".
const emit = defineEmits<{ 'update:modelValue': [value: T] }>();
</script>

<template>
    <fieldset :aria-label="label">
        <Button
            v-for="option in options"
            :key="option.value"
            :aria-pressed="modelValue === option.value"
            :class="cn('text-muted-foreground', modelValue === option.value && 'bg-muted text-foreground')"
            size="sm"
            variant="ghost"
            @click="emit('update:modelValue', option.value)"
            ><component :is="option.icon" v-if="option.icon" data-icon="inline-start" />{{ option.label }}
        </Button>
    </fieldset>
</template>
