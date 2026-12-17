<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';

defineProps<{ registrationOpen?: boolean; status?: string }>();
</script>

<template>
    <AuthCard title="Sign in" description="Enter your email and password to access your workspaces." :status="status">
        <Form
            action="/login"
            method="post"
            :reset-on-error="['password']"
            v-slot="{ errors, processing }"
            class="grid gap-4"
        >
            <AuthField name="email" label="Email" type="email" autofill="email" :error="errors.email" />
            <AuthField
                name="password"
                label="Password"
                type="password"
                autofill="current-password"
                :error="errors.password"
            />
            <p v-if="errors.form" role="alert" class="text-sm text-destructive">{{ errors.form }}</p>
            <Button type="submit" class="w-full" :disabled="processing">{{
                processing ? 'Please wait…' : 'Sign in'
            }}</Button>
            <Link href="/forgot-password" class="text-sm font-medium underline underline-offset-4"
                >Forgot your password?</Link
            >
        </Form>
        <p v-if="registrationOpen" class="mt-4 text-center text-sm text-muted-foreground">
            New here?
            <Link href="/register" class="font-medium text-foreground underline underline-offset-4"
                >Create an account</Link
            >
        </p>
    </AuthCard>
</template>
