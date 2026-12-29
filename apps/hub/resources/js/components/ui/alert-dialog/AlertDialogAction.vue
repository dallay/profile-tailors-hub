<script lang="ts" setup>
import type { AlertDialogActionProps } from 'reka-ui';
import { AlertDialogAction } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';
import { buttonVariants } from '@/components/ui/button';
import { reactiveOmit } from '@vueuse/core';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        AlertDialogActionProps & {
            class?: HTMLAttributes['class'];
            variant?: ButtonVariants['variant'];
            size?: ButtonVariants['size'];
        }
    >(),
    {
        variant: 'default',
        size: 'default',
    },
);

const delegatedProps = reactiveOmit(props, 'class', 'variant', 'size');
</script>

<template>
    <AlertDialogAction
        :class="cn('', buttonVariants({ variant, size }), props.class)"
        data-slot="alert-dialog-action"
        v-bind="delegatedProps"
    >
        <slot />
    </AlertDialogAction>
</template>
