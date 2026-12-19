<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import type { InputGroupVariants } from '.';
import { cn } from 'cn';
import { inputGroupAddonVariants } from '.';

const props = withDefaults(
    defineProps<{
        align?: InputGroupVariants['align'];
        class?: HTMLAttributes['class'];
    }>(),
    {
        align: 'inline-start',
    },
);

function focusInput(currentTarget: EventTarget | null) {
    const element = currentTarget as HTMLElement | null;
    element?.parentElement?.querySelector<HTMLElement>('input, textarea')?.focus();
}

function handleInputGroupAddonClick(e: MouseEvent) {
    const target = e.target as HTMLElement | null;
    if (target && target.closest('button')) {
        return;
    }
    focusInput(e.currentTarget);
}

function handleInputGroupAddonKeydown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    if (target?.closest('button')) return;
    e.preventDefault();
    focusInput(e.currentTarget);
}
</script>

<template>
    <div
        role="group"
        tabindex="0"
        data-slot="input-group-addon"
        :data-align="props.align"
        :class="cn(inputGroupAddonVariants({ align: props.align }), props.class)"
        @click="handleInputGroupAddonClick"
        @keydown.enter.space="handleInputGroupAddonKeydown"
    >
        <slot />
    </div>
</template>
