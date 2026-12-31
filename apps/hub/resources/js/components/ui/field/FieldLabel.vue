<script lang="ts" setup>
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
        :id="props.id"
        :class="
            cn(
                'has-data-[state=checked]:bg-primary/5 has-data-[state=checked]:border-primary/30 dark:has-data-[state=checked]:border-primary/20 dark:has-data-[state=checked]:bg-primary/10 gap-2 text-sm font-medium group-data-[disabled=true]/field:opacity-50 has-[>[data-slot=field]]:rounded-lg has-[>[data-slot=field]]:border *:data-[slot=field]:p-2.5 group/field-label peer/field-label flex w-fit leading-snug',
                'has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col',
                props.class,
            )
        "
        :for="props.for"
        data-slot="field-label"
    >
        {{ props.text }}
    </label>
</template>
