<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { useId } from 'vue';
import { Input } from '@/components/ui/input';
import { cn } from 'cn';

const props = defineProps<{
    id?: string;
    class?: HTMLAttributes['class'];
}>();
const fallbackId = useId();
</script>

<template>
    <Input
        :id="props.id ?? fallbackId"
        :class="
            cn(
                'rounded-none border-0 bg-transparent shadow-none ring-0 focus-visible:ring-0 disabled:bg-transparent aria-invalid:ring-0 dark:bg-transparent dark:disabled:bg-transparent flex-1',
                props.class,
            )
        "
        data-slot="input-group-control"
    />
</template>
