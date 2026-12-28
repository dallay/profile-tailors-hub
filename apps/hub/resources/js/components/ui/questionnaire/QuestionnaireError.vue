<script lang="ts" setup>
import type { PrimitiveProps } from 'reka-ui';
import { Primitive } from 'reka-ui';
import type { HTMLAttributes } from 'vue';
import { computed, onBeforeUnmount, useId } from 'vue';
import { injectQuestionnaireItemContext } from './useQuestionnaire';
import { cn } from 'cn';

const props = withDefaults(
    defineProps<
        PrimitiveProps & {
            class?: HTMLAttributes['class'];
            id?: string;
        }
    >(),
    {
        as: 'p',
    },
);

const item = injectQuestionnaireItemContext();

const errorId = props.id ?? useId();
const unregisterError = item.registerError(errorId);

const fallback = computed(() =>
    item.required.value ? 'Choose an answer to continue.' : 'Choose an answer or skip this question.',
);

onBeforeUnmount(unregisterError);
</script>

<template>
    <Primitive
        :id="errorId"
        :as="props.as"
        :as-child="props.asChild"
        :class="cn('mt-2 text-sm text-brand-destructive-text', props.class)"
        :data-invalid="item.invalid.value ? '' : undefined"
        :hidden="!item.invalid.value"
        :role="item.invalid.value ? 'alert' : undefined"
        data-slot="questionnaire-error"
    >
        <slot :invalid="item.invalid.value">
            {{ fallback }}
        </slot>
    </Primitive>
</template>
