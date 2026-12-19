<script setup lang="ts">
import { computed } from 'vue';
import { t } from '@/lib/locale';

const props = defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();

const messages: Record<number, [string, string]> = {
    401: ['Sign in to continue.', 'Para continuar, inicia sesión.'],
    403: ['You don’t have permission to access this page.', 'No tienes permiso para acceder a esta página.'],
    404: ['The page you requested could not be found.', 'No se encontró la página que solicitaste.'],
    419: [
        'Your session has expired. Sign in again to continue.',
        'Tu sesión venció. Inicia sesión de nuevo para continuar.',
    ],
    500: ['Something went wrong. Please try again later.', 'Ocurrió un error. Vuelve a intentarlo más tarde.'],
    503: ['This service is temporarily unavailable.', 'Este servicio no está disponible temporalmente.'],
};
const message = computed(() => {
    const description = messages[props.error.status];
    return description ? t(...description) : props.error.message;
});
</script>

<template>
    <div class="flex min-h-dvh items-center justify-center bg-background px-6 text-foreground">
        <main class="flex items-center gap-4 text-muted-foreground" aria-labelledby="error-heading">
            <h1 id="error-heading" class="sr-only">{{ t('Request error', 'Error de solicitud') }}</h1>
            <span class="border-r border-border pr-4 text-lg font-medium text-foreground">
                {{ error.status }}
            </span>
            <p class="text-sm">{{ message }}</p>
        </main>
    </div>
</template>
