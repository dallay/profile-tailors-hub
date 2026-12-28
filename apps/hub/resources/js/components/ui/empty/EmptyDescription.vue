<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <p
        :class="
            cn(
                'text-sm/relaxed text-muted-foreground [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-brand-red-text',
                props.class,
            )
        "
        data-slot="empty-description"
    >
        <slot />
    </p>
</template>
