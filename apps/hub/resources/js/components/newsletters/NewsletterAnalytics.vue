<script lang="ts" setup>
import { toRefs } from 'vue';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const { analytics } = toRefs(useNewsletterWorkspace().props);
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">
            {{ t('Publication analytics', 'Analítica de la publicación') }}
        </h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Counts come from recorded subscribers and delivery states.',
                    'Los conteos usan suscriptores y estados de entrega registrados.',
                )
            }}
        </p>
    </header>
    <Empty v-if="analytics.subscribers === 0 && analytics.sent === 0 && analytics.pending === 0">
        <EmptyHeader>
            <EmptyTitle>{{ t('No analytics yet', 'Todavía no hay analítica') }}</EmptyTitle>
            <EmptyDescription
                >{{
                    t(
                        'Subscriber and delivery results will appear when this publication has activity.',
                        'Los resultados aparecerán cuando esta publicación tenga actividad.',
                    )
                }}
            </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-3">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Subscribers', 'Suscriptores') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ analytics.subscribers }}
                    </p></CardContent
                >
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Active subscribers', 'Suscriptores activos') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ analytics.activeSubscribers }}
                    </p></CardContent
                >
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Sent deliveries', 'Entregas enviadas') }}</CardTitle>
                </CardHeader>
                <CardContent><p class="text-3xl font-semibold tabular-nums">{{ analytics.sent }}</p></CardContent>
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Pending', 'Pendientes') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ analytics.pending }}
                    </p></CardContent
                >
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Uncertain', 'Inciertas') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ analytics.uncertain }}
                    </p></CardContent
                >
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Failed', 'Fallidas') }}</CardTitle>
                </CardHeader>
                <CardContent
                    ><p class="text-3xl font-semibold tabular-nums">
                        {{ analytics.failed }}
                    </p></CardContent
                >
            </Card>
        </article>
    </div>
</template>
