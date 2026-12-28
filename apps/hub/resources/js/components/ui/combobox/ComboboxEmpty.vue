<script lang="ts" setup>
import type { ComboboxEmptyProps } from 'reka-ui';
import { ComboboxEmpty } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { reactiveOmit } from '@vueuse/core';

const props = defineProps<ComboboxEmptyProps & { class?: HTMLAttributes['class'] }>();

const delegatedProps = reactiveOmit(props, 'class');
</script>

<template>
    <ComboboxEmpty
        :class="
            cn(
                'text-muted-foreground hidden w-full justify-center py-2 text-center text-sm group-data-empty/combobox-content:flex',
                props.class,
            )
        "
        data-slot="combobox-empty"
        v-bind="delegatedProps"
    >
        <slot />
    </ComboboxEmpty>
</template>
