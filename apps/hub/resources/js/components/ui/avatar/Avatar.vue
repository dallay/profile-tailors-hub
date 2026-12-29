<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { AvatarVariants } from '.';
import { avatarVariants } from '.';
import { AvatarRoot } from 'reka-ui';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
    size?: AvatarVariants['size'];
}>();
</script>

<template>
    <AvatarRoot :class="cn(avatarVariants({ size }), props.class)" :data-size="size ?? 'default'" data-slot="avatar">
        <slot />
    </AvatarRoot>
</template>
