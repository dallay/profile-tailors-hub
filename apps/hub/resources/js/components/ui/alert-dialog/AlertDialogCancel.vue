<script lang="ts" setup>
import type { AlertDialogCancelProps } from 'reka-ui';
import { AlertDialogCancel } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        AlertDialogCancelProps & {
            class?: HTMLAttributes['class'];
            variant?: ButtonVariants['variant'];
            size?: ButtonVariants['size'];
        }
    >(),
    {
        variant: 'outline',
        size: 'default',
    },
);

const delegatedProps = reactiveOmit(props, 'class', 'variant', 'size');
</script>

<template>
    <AlertDialogCancel
        :class="cn('', buttonVariants({ variant, size }), props.class)"
        data-slot="alert-dialog-cancel"
        v-bind="delegatedProps"
    >
        <slot />
    </AlertDialogCancel>
</template>
