<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import { Primitive } from 'reka-ui';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div class="relative w-full overflow-x-auto" data-slot="table-container">
        <Primitive :class="cn('w-full caption-bottom text-sm', props.class)" as="table" data-slot="table">
            <slot />
        </Primitive>
    </div>
</template>
