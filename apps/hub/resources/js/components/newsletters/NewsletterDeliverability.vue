<script lang="ts" setup>
import { toRefs } from 'vue';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const { analytics, deliverability } = toRefs(useNewsletterWorkspace().props);
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">{{ t('Deliverability', 'Entregabilidad') }}</h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Only provider outcomes and suppression states are shown.',
                    'Solo se muestran resultados del proveedor y estados de supresión.',
                )
            }}
        </p>
    </header>
    <Empty v-if="analytics.sent === 0 && deliverability.bounced === 0 && deliverability.complained === 0">
        <EmptyHeader>
            <EmptyTitle>{{ t('No delivery outcomes yet', 'Todavía no hay resultados de entrega') }}</EmptyTitle>
            <EmptyDescription
                >{{
                    t(
                        'Results will appear after email deliveries are recorded.',
                        'Los resultados aparecerán cuando se registren entregas de correo.',
                    )
                }}
            </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-3">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Bounced', 'Rebotados') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ deliverability.bounced }}
                    </p></CardContent
                >
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Complaints', 'Quejas') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ deliverability.complained }}
                    </p></CardContent
                >
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Suppressed', 'Suprimidos') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ analytics.suppressed }}
                    </p></CardContent
                >
            </Card>
        </article>
    </div>
    <p class="text-sm text-muted-foreground">
        {{
            t(
                'Open and click metrics are not available in the current provider data.',
                'No hay métricas de aperturas y clics en los datos actuales del proveedor.',
            )
        }}
    </p>
</template>
