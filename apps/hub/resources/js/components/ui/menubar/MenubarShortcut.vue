<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <span
        data-slot="menubar-shortcut"
        :class="
            cn(
                'text-muted-foreground group-focus/menubar-item:text-brand-on-primary text-xs tracking-widest ml-auto',
                props.class,
            )
        "
    >
        <slot />
    </span>
</template>
