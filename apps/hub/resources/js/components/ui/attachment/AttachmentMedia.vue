<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { AttachmentMediaVariants } from '.';
import { attachmentMediaVariants } from '.';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
    variant?: AttachmentMediaVariants['variant'];
}>();
</script>

<template>
    <div
        :class="cn(attachmentMediaVariants({ variant }), props.class)"
        :data-variant="variant"
        data-slot="attachment-media"
    >
        <slot />
    </div>
</template>
