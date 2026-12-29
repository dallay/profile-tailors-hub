<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Button, type ButtonVariants } from '@/components/ui/button';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';

export type EmptyStateAction =
    | {
          label: string;
          href: string;
          variant?: ButtonVariants['variant'];
      }
    | {
          label: string;
          onClick: () => void;
          variant?: ButtonVariants['variant'];
          disabled?: boolean;
      };

const props = withDefaults(
    defineProps<{
        title: string;
        description: string;
        titleAs?: 'div' | 'h2' | 'h3';
        actions?: EmptyStateAction[];
        class?: HTMLAttributes['class'];
    }>(),
    {
        titleAs: 'div',
        actions: () => [],
    },
);
</script>

<template>
    <Empty :class="props.class">
        <EmptyHeader>
            <EmptyTitle :as="props.titleAs">{{ props.title }}</EmptyTitle>
            <EmptyDescription>{{ props.description }}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent v-if="props.actions.length || $slots.default">
            <div v-if="props.actions.length" class="flex flex-wrap items-center justify-center gap-2">
                <template v-for="action in props.actions" :key="action.label">
                    <Button v-if="'href' in action" as-child :variant="action.variant ?? 'outline'" size="sm">
                        <Link :href="action.href">{{ action.label }}</Link>
                    </Button>
                    <Button
                        v-else
                        type="button"
                        :variant="action.variant ?? 'outline'"
                        size="sm"
                        :disabled="action.disabled"
                        @click="action.onClick()"
                    >
                        {{ action.label }}
                    </Button>
                </template>
            </div>
            <slot />
        </EmptyContent>
    </Empty>
</template>
