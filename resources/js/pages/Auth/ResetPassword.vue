<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';

defineProps<{ email: string; token: string; status?: string }>();
</script>
<template>
    <AuthCard title="Set a new password" description="Use a new password for this account." :status="status">
        <Form
            action="/reset-password"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            v-slot="{ errors, processing }"
            class="grid gap-4"
        >
            <input type="hidden" name="token" :value="token" />
            <AuthField name="email" label="Email" type="email" autofill="email" :value="email" :error="errors.email" />
            <AuthField
                name="password"
                label="New password"
                type="password"
                autofill="new-password"
                :error="errors.password"
            />
            <AuthField
                name="password_confirmation"
                label="Confirm new password"
                type="password"
                autofill="new-password"
                :error="errors.password_confirmation"
            />
            <p v-if="errors.token || errors.form" role="alert" class="text-sm text-destructive">
                {{ errors.token || errors.form }}
            </p>
            <Button type="submit" class="w-full" :disabled="processing">Save new password</Button>
            <Link href="/login" class="text-sm font-medium underline underline-offset-4">Back to sign in</Link>
        </Form>
    </AuthCard>
</template>
