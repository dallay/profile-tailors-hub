<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';

defineProps<{ status?: string }>();
</script>
<template>
    <AuthCard
        title="Reset your password"
        description="Enter your email address to request a reset link."
        :status="status"
    >
        <Form action="/forgot-password" method="post" v-slot="{ errors, processing }" class="grid gap-4">
            <AuthField name="email" label="Email" type="email" autofill="email" :error="errors.email" />
            <Button type="submit" class="w-full" :disabled="processing">Send reset link</Button>
            <Link href="/login" class="text-sm font-medium underline underline-offset-4">Back to sign in</Link>
        </Form>
    </AuthCard>
</template>
