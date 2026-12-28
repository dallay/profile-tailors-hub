<script lang="ts" setup>
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ status?: string }>();
</script>
<template>
    <AuthCard
        :description="
            t(
                'Enter your email address to request a reset link.',
                'Escribe tu correo para solicitar un enlace de restablecimiento.',
            )
        "
        :status="status"
        :title="t('Reset your password', 'Restablece tu contraseña')"
    >
        <Form v-slot="{ errors, processing }" action="/forgot-password" class="grid gap-4" method="post">
            <AuthField
                :error="errors.email"
                :label="t('Email', 'Correo electrónico')"
                autofill="email"
                name="email"
                type="email"
            />
            <Button :disabled="processing" class="w-full" type="submit"
                >{{ t('Send reset link', 'Enviar enlace') }}
            </Button>
            <Link class="text-sm font-medium underline underline-offset-4" href="/login"
                >{{ t('Back to sign in', 'Volver al inicio de sesión') }}
            </Link>
        </Form>
    </AuthCard>
</template>
