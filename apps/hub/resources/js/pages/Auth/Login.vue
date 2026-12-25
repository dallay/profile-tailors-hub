<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ registrationOpen?: boolean; status?: string }>();
</script>

<template>
    <AuthCard
        :title="t('Sign in', 'Iniciar sesión')"
        :description="
            t(
                'Enter your email and password to access your workspaces.',
                'Escribe tu correo y contraseña para acceder a tus espacios de trabajo.',
            )
        "
        :status="status"
    >
        <Form
            action="/login"
            method="post"
            :reset-on-error="['password']"
            v-slot="{ errors, processing }"
            class="grid gap-4"
        >
            <AuthField
                name="email"
                :label="t('Email', 'Correo electrónico')"
                type="email"
                autofill="email"
                :error="errors.email"
            />
            <AuthField
                name="password"
                :label="t('Password', 'Contraseña')"
                type="password"
                autofill="current-password"
                :error="errors.password"
            />
            <p v-if="errors.form" role="alert" class="text-sm text-brand-destructive-text">{{ errors.form }}</p>
            <Button type="submit" class="w-full" :disabled="processing">{{
                processing ? t('Please wait…', 'Espera…') : t('Sign in', 'Iniciar sesión')
            }}</Button>
            <Link href="/forgot-password" class="text-sm font-medium underline underline-offset-4">{{
                t('Forgot your password?', '¿Olvidaste tu contraseña?')
            }}</Link>
        </Form>
        <p v-if="registrationOpen" class="mt-4 text-center text-sm text-muted-foreground">
            {{ t('New here?', '¿Eres nuevo?') }}
            <Link href="/register" class="font-medium text-foreground underline underline-offset-4">{{
                t('Create an account', 'Crear una cuenta')
            }}</Link>
        </p>
    </AuthCard>
</template>
