<script lang="ts" setup>
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ email: string; token: string; status?: string }>();
</script>
<template>
    <AuthCard
        :description="t('Use a new password for this account.', 'Usa una contraseña nueva para esta cuenta.')"
        :status="status"
        :title="t('Set a new password', 'Establece una contraseña nueva')"
    >
        <Form
            v-slot="{ errors, processing }"
            :reset-on-error="['password', 'password_confirmation']"
            action="/reset-password"
            class="grid gap-4"
            method="post"
        >
            <input :value="token" name="token" type="hidden" />
            <AuthField
                :error="errors.email"
                :label="t('Email', 'Correo electrónico')"
                :value="email"
                autofill="email"
                name="email"
                type="email"
            />
            <AuthField
                :error="errors.password"
                :label="t('New password', 'Contraseña nueva')"
                autofill="new-password"
                name="password"
                type="password"
            />
            <AuthField
                :error="errors.password_confirmation"
                :label="t('Confirm new password', 'Confirma la contraseña nueva')"
                autofill="new-password"
                name="password_confirmation"
                type="password"
            />
            <p v-if="errors.token || errors.form" class="text-sm text-brand-destructive-text" role="alert">
                {{ errors.token || errors.form }}
            </p>
            <Button :disabled="processing" class="w-full" type="submit"
                >{{ t('Save new password', 'Guardar contraseña nueva') }}
            </Button>
            <Link class="text-sm font-medium underline underline-offset-4" href="/login"
                >{{ t('Back to sign in', 'Volver al inicio de sesión') }}
            </Link>
        </Form>
    </AuthCard>
</template>
