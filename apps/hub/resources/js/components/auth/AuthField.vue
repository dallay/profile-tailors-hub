<script setup lang="ts">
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
            :name="name"
            :type="type"
            :autocomplete="autofill"
            :defaultValue="value ?? ''"
            :readonly="readonly"
            :aria-invalid="error ? true : undefined"
            :aria-describedby="error ? `${name}-error` : undefined"
            required
            class="h-10 w-full rounded-md border border-input bg-background px-3 text-base shadow-xs focus-visible:outline-2 focus-visible:outline-ring aria-invalid:border-destructive"
        />
        <p v-if="error" :id="`${name}-error`" role="alert" class="text-sm text-brand-destructive-text">
            {{ error }}
        </p>
    </div>
</template>
