<script lang="ts" setup>
import type { SelectLabelProps } from 'reka-ui';
import { SelectLabel } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<SelectLabelProps & { class?: HTMLAttributes['class'] }>();
</script>

<template>
    <SelectLabel :class="cn('text-muted-foreground px-1.5 py-1 text-xs', props.class)" data-slot="select-label">
        <slot />
    </SelectLabel>
</template>
