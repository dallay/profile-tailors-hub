<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { Separator } from '@/components/ui/separator';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div
        :class="cn('-my-2 h-5 text-sm group-data-[variant=outline]/field-group:-mb-2 relative', props.class)"
        :data-content="!!$slots.default"
        data-slot="field-separator"
    >
        <Separator class="absolute inset-0 top-1/2" />
        <span
            v-if="$slots.default"
            class="text-muted-foreground px-2 relative mx-auto block w-fit bg-background"
            data-slot="field-separator-content"
        >
            <slot />
        </span>
    </div>
</template>
