<script lang="ts" setup>
import type { PrimitiveProps } from 'reka-ui';
import { Primitive } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { injectQuestionnaireItemContext } from './useQuestionnaire';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PrimitiveProps & {
            class?: HTMLAttributes['class'];
        }
    >(),
    {
        as: 'div',
    },
);

const item = injectQuestionnaireItemContext();
</script>

<template>
    <Primitive
        :as="props.as"
        :as-child="props.asChild"
        :class="cn('gap-2 group/questionnaire-choices grid min-w-0', props.class)"
        :data-shortcuts="item.shortcuts.value ?? undefined"
        data-slot="questionnaire-choices"
    >
        <slot :shortcuts="item.shortcuts.value" />
    </Primitive>
</template>
