<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
    for: string;
    id?: string;
    text: string;
}>();
</script>

<template>
    <label
        :for="props.for"
        :id="props.id"
        data-slot="field-label"
        :class="
            cn(
                'has-data-checked:bg-primary/5 has-data-checked:border-primary/30 dark:has-data-checked:border-primary/20 dark:has-data-checked:bg-primary/10 gap-2 text-sm font-medium group-data-[disabled=true]/field:opacity-50 has-[>[data-slot=field]]:rounded-lg has-[>[data-slot=field]]:border *:data-[slot=field]:p-2.5 group/field-label peer/field-label flex w-fit leading-snug',
                'has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col',
                props.class,
            )
        "
    >
        {{ props.text }}
    </label>
</template>
