<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { FieldVariants } from '.';
import { fieldVariants } from '.';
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
