<script lang="ts" setup>
defineProps<{
    name: string;
    label: string;
    type: 'text' | 'email' | 'password';
    autofill: 'name' | 'email' | 'current-password' | 'new-password';
    error?: string;
    value?: string;
    readonly?: boolean;
}>();
</script>

<template>
    <div class="grid gap-2">
        <label :for="name" class="text-sm font-medium">{{ label }}</label>
        <input
            :id="name"
            :aria-describedby="error ? `${name}-error` : undefined"
            :aria-invalid="error ? true : undefined"
            :autocomplete="autofill"
            :defaultValue="value ?? ''"
            :name="name"
            :readonly="readonly"
            :type="type"
            class="h-10 w-full rounded-md border border-input bg-background px-3 text-base shadow-xs focus-visible:outline-2 focus-visible:outline-ring aria-invalid:border-destructive"
            required
        />
        <p v-if="error" :id="`${name}-error`" class="text-sm text-brand-destructive-text" role="alert">
            {{ error }}
        </p>
    </div>
</template>
