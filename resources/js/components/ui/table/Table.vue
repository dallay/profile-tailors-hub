<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from 'cn';
import { Primitive } from 'reka-ui';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div data-slot="table-container" class="relative w-full overflow-x-auto">
        <Primitive as="table" data-slot="table" :class="cn('w-full caption-bottom text-sm', props.class)">
            <slot />
        </Primitive>
    </div>
</template>
