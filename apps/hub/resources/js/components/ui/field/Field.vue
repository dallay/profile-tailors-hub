<script lang="ts" setup>
import { type HTMLAttributes, provide, useId } from 'vue';
import type { FieldVariants } from '.';
import { createFieldContext, FIELD_CONTEXT_KEY, fieldVariants } from '.';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<{
        class?: HTMLAttributes['class'];
        orientation?: FieldVariants['orientation'];
    }>(),
    {
        orientation: 'vertical',
    },
);

provide(FIELD_CONTEXT_KEY, createFieldContext(useId()));
</script>

<template>
    <fieldset
        :class="cn(fieldVariants({ orientation }), props.class)"
        :data-orientation="orientation"
        data-slot="field"
    >
        <slot />
    </fieldset>
</template>
