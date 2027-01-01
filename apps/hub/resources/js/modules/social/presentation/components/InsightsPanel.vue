<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import type { PostCounts } from '@/modules/social/domain/lists';

const props = defineProps<{ counts: PostCounts; networkName: string }>();

const { t } = useI18n();
const hasLocalMetrics = computed(() => props.counts.measured > 0);
const metrics = computed(() => [
    { label: t('social.insights.queue'), value: props.counts.queue },
    { label: t('social.insights.published'), value: props.counts.published },
    { label: t('social.insights.drafts'), value: props.counts.drafts },
]);
</script>

<template>
    <section class="grid gap-4">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('social.insights.title') }}</CardTitle>
                    <CardDescription>{{ t('social.insights.description', { network: networkName }) }} </CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty v-if="!hasLocalMetrics">
                        <EmptyHeader>
                            <EmptyTitle as="h3">{{ t('social.insights.emptyTitle') }} </EmptyTitle>
                            <EmptyDescription>{{ t('social.insights.emptyDescription') }} </EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                    <dl v-else class="grid gap-4 sm:grid-cols-3">
                        <div
                            v-for="metric in metrics"
                            :key="metric.label"
                            data-slot="insight-metric"
                            class="rounded-md border p-3"
                        >
                            <dt class="text-sm text-muted-foreground">{{ metric.label }}</dt>
                            <dd class="mt-1 text-2xl font-semibold tabular-nums">{{ metric.value }}</dd>
                        </div>
                    </dl>
                </CardContent>
            </Card>
        </article>
    </section>
</template>
