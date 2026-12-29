<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, onMounted, ref } from 'vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';
import { errorPageActions, type ErrorPageActionKind } from '@/lib/request-errors';

const props = defineProps<{
    error: {
        status: number;
        message: string;
    };
    accountName?: string;
}>();

const page = usePage<{ accountName?: string }>();
const canGoBack = ref(false);
onMounted(() => {
    canGoBack.value = typeof window !== 'undefined' && window.history.length > 1;
});

const signedIn = computed(() => Boolean((props.accountName ?? page.props.accountName ?? '').trim()));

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
const recoveryActions = computed(() => errorPageActions(props.error.status, signedIn.value, canGoBack.value));

function runAction(kind: ErrorPageActionKind) {
    if (typeof window === 'undefined') return;
    if (kind === 'reload') window.location.reload();
    else if (kind === 'back') window.history.back();
}
</script>

<template>
    <div class="flex min-h-dvh items-center justify-center bg-background px-6 text-foreground">
        <main class="grid max-w-md justify-items-center gap-6 text-center" aria-labelledby="error-heading">
            <div class="flex items-center gap-4 text-left text-muted-foreground">
                <h1 id="error-heading" class="sr-only">{{ t('Request error', 'Error de solicitud') }}</h1>
                <span class="border-r border-border pr-4 text-lg font-medium text-foreground tabular-nums">
                    {{ error.status }}
                </span>
                <p class="text-sm">{{ message }}</p>
            </div>
            <div class="flex flex-wrap items-center justify-center gap-2">
                <template v-for="action in recoveryActions" :key="action.kind + (action.href ?? '')">
                    <Button v-if="action.href" as-child :variant="action.primary ? 'default' : 'outline'" size="sm">
                        <Link :href="action.href">{{ t(...action.label) }}</Link>
                    </Button>
                    <Button
                        v-else
                        type="button"
                        :variant="action.primary ? 'default' : 'outline'"
                        size="sm"
                        @click="runAction(action.kind)"
                    >
                        {{ t(...action.label) }}
                    </Button>
                </template>
            </div>
        </main>
    </div>
</template>
