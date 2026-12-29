<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <ul
        :class="
            cn(
                'border-sidebar-border mx-3.5 translate-x-px gap-1 border-l px-2.5 py-0.5 group-data-[collapsible=icon]:hidden flex min-w-0 flex-col',
                props.class,
            )
        "
        data-sidebar="menu-sub"
        data-slot="sidebar-menu-sub"
    >
        <slot />
    </ul>
</template>
