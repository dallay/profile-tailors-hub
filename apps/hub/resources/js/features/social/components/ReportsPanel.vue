<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { PostCounts } from '@/features/social/domain/lists';

const props = defineProps<{ counts: PostCounts; networkName: string }>();

const { t } = useI18n();
const hasLocalMetrics = computed(() => props.counts.measured > 0);
const rows = computed(() => [
    { label: t('social.reports.rows.drafts'), value: props.counts.drafts },
    { label: t('social.reports.rows.scheduled'), value: props.counts.scheduled },
    { label: t('social.reports.rows.queued'), value: props.counts.queued },
    { label: t('social.reports.rows.published'), value: props.counts.published },
    { label: t('social.reports.rows.failed'), value: props.counts.failed },
    { label: t('social.reports.rows.uncertain'), value: props.counts.uncertain },
]);
</script>

<template>
    <section class="grid gap-4">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('social.reports.title') }}</CardTitle>
                    <CardDescription>{{ t('social.reports.description') }} </CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty v-if="!hasLocalMetrics">
                        <EmptyHeader>
                            <EmptyTitle as="h3">{{ t('social.reports.emptyTitle') }} </EmptyTitle>
                            <EmptyDescription>{{ t('social.reports.emptyDescription') }} </EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                    <Table v-else>
                        <TableCaption>
                            {{ t('social.reports.caption', { network: networkName }) }}
                        </TableCaption>
                        <TableHeader>
                            <TableRow>
                                <TableHead scope="col">{{ t('social.reports.state') }}</TableHead>
                                <TableHead class="text-right" scope="col">{{ t('social.reports.posts') }} </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow v-for="row in rows" :key="row.label">
                                <TableCell>{{ row.label }}</TableCell>
                                <TableCell class="text-right tabular-nums">{{ row.value }}</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </article>
    </section>
</template>
