<script lang="ts" setup>
import { toRefs } from 'vue';
import { useI18n } from 'vue-i18n';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { useNewsletterWorkspace } from './workspace';

const { analytics } = toRefs(useNewsletterWorkspace().props);
const { t } = useI18n();
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">
            {{ t('newsletters.analytics.title') }}
        </h2>
        <p class="text-sm text-muted-foreground">
            {{ t('newsletters.analytics.description') }}
        </p>
    </header>
    <Empty v-if="analytics.subscribers === 0 && analytics.sent === 0 && analytics.pending === 0">
        <EmptyHeader>
            <EmptyTitle>{{ t('newsletters.analytics.emptyTitle') }}</EmptyTitle>
            <EmptyDescription>{{ t('newsletters.analytics.emptyDescription') }} </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-3">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('newsletters.analytics.subscribers') }}</CardTitle>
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
                    <CardTitle>{{ t('newsletters.analytics.activeSubscribers') }}</CardTitle>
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
                    <CardTitle>{{ t('newsletters.analytics.sentDeliveries') }}</CardTitle>
                </CardHeader>
                <CardContent><p class="text-3xl font-semibold tabular-nums">{{ analytics.sent }}</p></CardContent>
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('newsletters.analytics.pending') }}</CardTitle>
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
                    <CardTitle>{{ t('newsletters.analytics.uncertain') }}</CardTitle>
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
                    <CardTitle>{{ t('newsletters.analytics.failed') }}</CardTitle>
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
