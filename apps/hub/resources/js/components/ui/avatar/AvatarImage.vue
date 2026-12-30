<script lang="ts" setup>
import type { AvatarImageProps } from 'reka-ui';
import { AvatarImage } from 'reka-ui';
import { computed, useAttrs } from 'vue';

const props = defineProps<AvatarImageProps>();
const attrs = useAttrs();
// reka-ui gives every avatar role="img", which a decorative image (alt="") must not carry.
const bindings = computed(() => (attrs.alt === '' ? { ...props, role: 'presentation' } : props));
</script>

<template>
    <AvatarImage class="rounded-full aspect-square size-full object-cover" data-slot="avatar-image" v-bind="bindings">
        <slot />
    </AvatarImage>
</template>
