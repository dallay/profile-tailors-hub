<script lang="ts" setup>
import { Form } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ status?: string }>();
</script>

<template>
    <AuthCard
        :description="
            t(
                'Follow the link in your inbox to verify your email address and continue.',
                'Abre el enlace de tu correo para verificar tu dirección y continuar.',
            )
        "
        :status="status"
        :title="t('Verify your email', 'Verifica tu correo electrónico')"
    >
        <div class="grid gap-3">
            <Form
                v-slot="{ errors, processing }"
                action="/email/verification-notification"
                class="grid gap-2"
                method="post"
            >
                <p v-if="errors.email" class="text-sm text-brand-destructive-text" role="alert">{{ errors.email }}</p>
                <Button :disabled="processing" class="w-full" type="submit"
                    >{{ t('Resend verification email', 'Reenviar correo de verificación') }}
                </Button>
            </Form>
            <Form v-slot="{ processing }" action="/logout" method="post">
                <Button :disabled="processing" class="w-full" type="submit" variant="outline"
                    >{{ t('Sign out', 'Cerrar sesión') }}
                </Button>
            </Form>
        </div>
    </AuthCard>
</template>
