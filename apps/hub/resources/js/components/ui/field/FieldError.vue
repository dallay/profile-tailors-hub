<script lang="ts" setup>
import { computed, type HTMLAttributes, inject, useSlots, watchEffect } from 'vue';
import { cn } from 'cn';
import { FIELD_CONTEXT_KEY } from './context';

const props = defineProps<{
    id?: string;
    class?: HTMLAttributes['class'];
    errors?: Array<string | { message: string | undefined } | undefined>;
}>();

const slots = useSlots();
const fieldContext = inject(FIELD_CONTEXT_KEY, null);

const content = computed(() => {
    if (!props.errors || props.errors.length === 0) return null;

    const uniqueErrors = [
        ...new Map(
            props.errors
                .map((error) => (typeof error === 'string' ? error : error?.message))
                .filter((message): message is string => Boolean(message))
                .map((message) => [message, message]),
        ).values(),
    ];

    if (uniqueErrors.length === 0) return null;

    if (uniqueErrors.length === 1) {
        return uniqueErrors[0];
    }

    return uniqueErrors;
});

const resolvedId = computed(() => props.id ?? fieldContext?.errorId);
const isRendered = computed(() => Boolean(slots.default || content.value));

watchEffect((onCleanup) => {
    if (!fieldContext || !isRendered.value || !resolvedId.value) return;
    const id = resolvedId.value;
    fieldContext.registerError(id);
    onCleanup(() => {
        fieldContext.unregisterError(id);
    });
});
</script>

<template>
    <div
        v-if="$slots.default || content"
        :id="resolvedId"
        :class="cn('text-destructive text-sm font-normal', props.class)"
        data-slot="field-error"
        role="alert"
    >
        <slot v-if="$slots.default" />

        <template v-else-if="typeof content === 'string'">
            {{ content }}
        </template>

        <ul v-else-if="Array.isArray(content)" class="ml-4 flex list-disc flex-col gap-1">
            <li v-for="(error, index) in content" :key="index">
                {{ error }}
            </li>
        </ul>
    </div>
</template>
