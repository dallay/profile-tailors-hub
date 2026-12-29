<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { InputGroupVariants } from '.';
import { inputGroupAddonVariants } from '.';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<{
        align?: InputGroupVariants['align'];
        /** Only use for decorative content with no interactive descendants. */
        decorative?: boolean;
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
    if (props.decorative || target?.closest('button')) return;
    e.preventDefault();
    focusInput(e.currentTarget);
}
</script>

<template>
    <div
        :aria-hidden="props.decorative ? true : undefined"
        :class="cn(inputGroupAddonVariants({ align: props.align }), props.class)"
        :data-align="props.align"
        :role="props.decorative ? undefined : 'group'"
        :tabindex="props.decorative ? undefined : 0"
        data-slot="input-group-addon"
        @click="handleInputGroupAddonClick"
        @keydown.enter.space="handleInputGroupAddonKeydown"
    >
        <slot />
    </div>
</template>
