<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ email: string; token: string; status?: string }>();
</script>
<template>
    <AuthCard
        :title="t('Set a new password', 'Establece una contraseña nueva')"
        :description="t('Use a new password for this account.', 'Usa una contraseña nueva para esta cuenta.')"
        :status="status"
    >
        <Form
            action="/reset-password"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            v-slot="{ errors, processing }"
            class="grid gap-4"
        >
            <input type="hidden" name="token" :value="token" />
            <AuthField
                name="email"
                :label="t('Email', 'Correo electrónico')"
                type="email"
                autofill="email"
                :value="email"
                :error="errors.email"
            />
            <AuthField
                name="password"
                :label="t('New password', 'Contraseña nueva')"
                type="password"
                autofill="new-password"
                :error="errors.password"
            />
            <AuthField
                name="password_confirmation"
                :label="t('Confirm new password', 'Confirma la contraseña nueva')"
                type="password"
                autofill="new-password"
                :error="errors.password_confirmation"
            />
            <p v-if="errors.token || errors.form" role="alert" class="text-sm text-brand-destructive-text">
                {{ errors.token || errors.form }}
            </p>
            <Button type="submit" class="w-full" :disabled="processing">{{
                t('Save new password', 'Guardar contraseña nueva')
            }}</Button>
            <Link href="/login" class="text-sm font-medium underline underline-offset-4">{{
                t('Back to sign in', 'Volver al inicio de sesión')
            }}</Link>
        </Form>
    </AuthCard>
</template>
