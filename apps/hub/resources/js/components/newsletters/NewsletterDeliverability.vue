<script lang="ts" setup>
import { toRefs } from 'vue';
import { useI18n } from 'vue-i18n';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { useNewsletterWorkspace } from './workspace';

const { analytics, deliverability } = toRefs(useNewsletterWorkspace().props);
const { t } = useI18n();
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">{{ t('newsletters.deliverability.title') }}</h2>
        <p class="text-sm text-muted-foreground">
            {{ t('newsletters.deliverability.description') }}
        </p>
    </header>
    <Empty v-if="analytics.sent === 0 && deliverability.bounced === 0 && deliverability.complained === 0">
        <EmptyHeader>
            <EmptyTitle>{{ t('newsletters.deliverability.emptyTitle') }}</EmptyTitle>
            <EmptyDescription>{{ t('newsletters.deliverability.emptyDescription') }} </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-3">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('newsletters.deliverability.bounced') }}</CardTitle>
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
                    <CardTitle>{{ t('newsletters.deliverability.complaints') }}</CardTitle>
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
                    <CardTitle>{{ t('newsletters.deliverability.suppressed') }}</CardTitle>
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
        {{ t('newsletters.deliverability.metricsUnavailable') }}
    </p>
</template>
