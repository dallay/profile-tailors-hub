<script lang="ts" setup>
import type { InputGroupButtonProps } from '.';
import { inputGroupButtonVariants } from '.';
import { Button } from '@/components/ui/button';
import { cn } from 'cn';

const props = withDefaults(defineProps<InputGroupButtonProps>(), {
    size: 'xs',
    variant: 'ghost',
});
</script>

<template>
    <Button
        :class="cn(inputGroupButtonVariants({ size: props.size }), props.class)"
        :data-size="props.size"
        :variant="props.variant"
        type="button"
    >
        <slot />
    </Button>
</template>
