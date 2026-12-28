<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Alert, AlertAction, AlertDescription, AlertTitle, type AlertVariants } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

const props = withDefaults(
    defineProps<{
        message: string;
        title?: string;
        variant?: AlertVariants['variant'];
        actionLabel?: string;
        actionDisabled?: boolean;
        class?: HTMLAttributes['class'];
    }>(),
    {
        variant: 'destructive',
        actionDisabled: false,
    },
);

const emit = defineEmits<{
    action: [];
}>();
</script>

<template>
    <Alert
        :variant="props.variant"
        :class="cn(props.actionLabel && 'flex flex-wrap items-center justify-between gap-3 pr-2.5', props.class)"
    >
        <div class="grid min-w-0 flex-1 gap-0.5">
            <AlertTitle v-if="props.title">{{ props.title }}</AlertTitle>
            <AlertDescription>{{ props.message }}</AlertDescription>
        </div>
        <AlertAction v-if="props.actionLabel" class="static shrink-0">
            <Button type="button" size="xs" variant="outline" :disabled="props.actionDisabled" @click="emit('action')">
                {{ props.actionLabel }}
            </Button>
        </AlertAction>
    </Alert>
</template>
