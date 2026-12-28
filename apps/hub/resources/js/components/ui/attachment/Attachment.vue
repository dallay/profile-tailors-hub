<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { AttachmentVariants } from '.';
import { attachmentVariants } from '.';
import { cn } from 'cn';

interface Props {
    size?: AttachmentVariants['size'];
    orientation?: AttachmentVariants['orientation'];
    state?: 'idle' | 'uploading' | 'processing' | 'error' | 'done';
    class?: HTMLAttributes['class'];
}

const props = withDefaults(defineProps<Props>(), {
    state: 'done',
    size: 'default',
    orientation: 'horizontal',
});
</script>

<template>
    <div
        :class="cn(attachmentVariants({ size, orientation }), props.class)"
        :data-orientation="orientation"
        :data-size="size"
        :data-state="state"
        data-slot="attachment"
    >
        <slot />
    </div>
</template>
