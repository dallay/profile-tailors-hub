<script lang="ts" setup>
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

defineProps<{ registrationOpen?: boolean; status?: string }>();
</script>

<template>
    <AuthCard
        :description="
            t(
                'Enter your email and password to access your workspaces.',
                'Escribe tu correo y contraseña para acceder a tus espacios de trabajo.',
            )
        "
        :status="status"
        :title="t('Sign in', 'Iniciar sesión')"
    >
        <Form
            v-slot="{ errors, processing }"
            :reset-on-error="['password']"
            action="/login"
            class="grid gap-4"
            method="post"
        >
            <AuthField
                :error="errors.email"
                :label="t('Email', 'Correo electrónico')"
                autofill="email"
                name="email"
                type="email"
            />
            <AuthField
                :error="errors.password"
                :label="t('Password', 'Contraseña')"
                autofill="current-password"
                name="password"
                type="password"
            />
            <p v-if="errors.form" class="text-sm text-brand-destructive-text" role="alert">{{ errors.form }}</p>
            <Button :disabled="processing" class="w-full" type="submit"
                >{{ processing ? t('Please wait…', 'Espera…') : t('Sign in', 'Iniciar sesión') }}
            </Button>
            <Link class="text-sm font-medium underline underline-offset-4" href="/forgot-password"
                >{{ t('Forgot your password?', '¿Olvidaste tu contraseña?') }}
            </Link>
        </Form>
        <p v-if="registrationOpen" class="mt-4 text-center text-sm text-muted-foreground">
            {{ t('New here?', '¿Eres nuevo?') }}
            <Link class="font-medium text-foreground underline underline-offset-4" href="/register"
                >{{ t('Create an account', 'Crear una cuenta') }}
            </Link>
        </p>
    </AuthCard>
</template>
