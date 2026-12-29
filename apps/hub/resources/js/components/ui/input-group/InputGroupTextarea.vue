<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { useId } from 'vue';
import { Textarea } from '@/components/ui/textarea';
import { cn } from 'cn';

const props = defineProps<{
    id?: string;
    class?: HTMLAttributes['class'];
}>();
const fallbackId = useId();
</script>

<template>
    <Textarea
        :id="props.id ?? fallbackId"
        :class="
            cn(
                'rounded-none border-0 bg-transparent py-2 shadow-none ring-0 focus-visible:ring-0 disabled:bg-transparent aria-invalid:ring-0 dark:bg-transparent dark:disabled:bg-transparent flex-1 resize-none',
                props.class,
            )
        "
        data-slot="input-group-control"
    />
</template>
