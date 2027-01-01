<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { escapeHeadText } from '@/lib/head-text';
import { errorPageActions, type ErrorPageActionKind } from '@/lib/request-errors';

const props = defineProps<{
    error: {
        status: number;
        message: string;
    };
    accountName?: string;
}>();

const page = usePage<{ accountName?: string }>();
const { t } = useI18n();
const canGoBack = ref(false);
onMounted(() => {
    canGoBack.value = typeof window !== 'undefined' && window.history.length > 1;
});

const signedIn = computed(() => Boolean((props.accountName ?? page.props.accountName ?? '').trim()));

const messages: Record<number, string> = {
    401: 'common.errors.unauthorized',
    403: 'common.errors.forbidden',
    404: 'common.errors.notFound',
    419: 'common.errors.expired',
    500: 'common.errors.generic',
    503: 'common.errors.unavailable',
};
const message = computed(() => {
    const description = messages[props.error.status];
    return description ? t(description) : props.error.message;
});
const pageTitle = computed(() => `${props.error.status}: ${t('common.errors.title')}`);
const recoveryActions = computed(() => errorPageActions(props.error.status, signedIn.value, canGoBack.value));

function runAction(kind: ErrorPageActionKind) {
    if (typeof window === 'undefined') return;
    if (kind === 'reload') window.location.reload();
    else if (kind === 'back') window.history.back();
}
</script>

<template>
    <Head><title>{{ escapeHeadText(pageTitle) }}</title></Head>
    <div class="flex min-h-dvh items-center justify-center bg-background px-6 text-foreground">
        <main class="grid max-w-md justify-items-center gap-6 text-center" aria-labelledby="error-heading">
            <div class="flex items-center gap-4 text-left text-muted-foreground">
                <h1 id="error-heading" class="sr-only">{{ t('common.errors.title') }}</h1>
                <span class="border-r border-border pr-4 text-lg font-medium text-foreground tabular-nums">
                    {{ error.status }}
                </span>
                <p class="text-sm">{{ message }}</p>
            </div>
            <div class="flex flex-wrap items-center justify-center gap-2">
                <template v-for="action in recoveryActions" :key="action.kind + (action.href ?? '')">
                    <Button v-if="action.href" as-child :variant="action.primary ? 'default' : 'outline'" size="sm">
                        <Link :href="action.href">{{ t(action.label) }}</Link>
                    </Button>
                    <Button
                        v-else
                        type="button"
                        :variant="action.primary ? 'default' : 'outline'"
                        size="sm"
                        @click="runAction(action.kind)"
                    >
                        {{ t(action.label) }}
                    </Button>
                </template>
            </div>
        </main>
    </div>
</template>
