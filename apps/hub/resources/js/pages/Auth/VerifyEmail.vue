<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ status?: string }>();
</script>

<template>
    <AuthCard
        :title="t('Verify your email', 'Verifica tu correo electrónico')"
        :description="
            t(
                'Follow the link in your inbox to verify your email address and continue.',
                'Abre el enlace de tu correo para verificar tu dirección y continuar.',
            )
        "
        :status="status"
    >
        <div class="grid gap-3">
            <Form
                action="/email/verification-notification"
                method="post"
                v-slot="{ errors, processing }"
                class="grid gap-2"
            >
                <p v-if="errors.email" role="alert" class="text-sm text-brand-destructive-text">{{ errors.email }}</p>
                <Button type="submit" class="w-full" :disabled="processing">{{
                    t('Resend verification email', 'Reenviar correo de verificación')
                }}</Button>
            </Form>
            <Form action="/logout" method="post" v-slot="{ processing }">
                <Button type="submit" class="w-full" variant="outline" :disabled="processing">{{
                    t('Sign out', 'Cerrar sesión')
                }}</Button>
            </Form>
        </div>
    </AuthCard>
</template>
