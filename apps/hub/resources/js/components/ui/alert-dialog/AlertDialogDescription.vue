<script lang="ts" setup>
import type { AlertDialogDescriptionProps } from 'reka-ui';
import { AlertDialogDescription } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<AlertDialogDescriptionProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <AlertDialogDescription
        :class="
            cn(
                'text-muted-foreground *:[a]:hover:text-foreground text-sm text-balance md:text-pretty *:[a]:underline *:[a]:underline-offset-3',
                props.class,
            )
        "
        data-slot="alert-dialog-description"
        v-bind="delegatedProps"
    >
        <slot />
    </AlertDialogDescription>
</template>
