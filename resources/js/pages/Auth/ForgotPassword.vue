<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ status?: string }>();
</script>
<template>
    <AuthCard
        :title="t('Reset your password', 'Restablece tu contraseña')"
        :description="
            t(
                'Enter your email address to request a reset link.',
                'Escribe tu correo para solicitar un enlace de restablecimiento.',
            )
        "
        :status="status"
    >
        <Form action="/forgot-password" method="post" v-slot="{ errors, processing }" class="grid gap-4">
            <AuthField
                name="email"
                :label="t('Email', 'Correo electrónico')"
                type="email"
                autofill="email"
                :error="errors.email"
            />
            <Button type="submit" class="w-full" :disabled="processing">{{
                t('Send reset link', 'Enviar enlace')
            }}</Button>
            <Link href="/login" class="text-sm font-medium underline underline-offset-4">{{
                t('Back to sign in', 'Volver al inicio de sesión')
            }}</Link>
        </Form>
    </AuthCard>
</template>
