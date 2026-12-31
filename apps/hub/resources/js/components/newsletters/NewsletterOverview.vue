<script setup lang="ts">
import { computed, toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { deliveryRecords, percentOf, setupSteps, type SetupStepId } from '@/lib/newsletter-overview';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { tabUrl } = workspace;
const { analytics, deliverability, activePublication, sender, templates } = toRefs(workspace.props);
const { t } = useI18n();

const records = computed(() => deliveryRecords(analytics.value));
const activeShare = computed(() => percentOf(analytics.value.activeSubscribers, analytics.value.subscribers));
const sentShare = computed(() => percentOf(analytics.value.sent, records.value));
const needsAttention = computed(() => analytics.value.uncertain + analytics.value.failed);
const providerReports = computed(() => deliverability.value.bounced + deliverability.value.complained);

const steps = computed(() =>
    setupSteps({
        description: activePublication.value.description,
        senderDomainStatus: sender.value?.domainStatus ?? null,
        templates: templates.value.length,
        subscribers: analytics.value.subscribers,
        deliveries: records.value,
    }),
);
const remainingSteps = computed(() => steps.value.filter((step) => !step.done).length);

const stepCopy: Record<SetupStepId, { title: string; detail: string }> = {
    identity: {
        title: 'newsletters.overview.setup.identity.title',
        detail: 'newsletters.overview.setup.identity.detail',
    },
    sender: {
        title: 'newsletters.overview.setup.sender.title',
        detail: 'newsletters.overview.setup.sender.detail',
    },
    template: {
        title: 'newsletters.overview.setup.template.title',
        detail: 'newsletters.overview.setup.template.detail',
    },
    subscribers: {
        title: 'newsletters.overview.setup.subscribers.title',
        detail: 'newsletters.overview.setup.subscribers.detail',
    },
    'first-issue': {
        title: 'newsletters.overview.setup.firstIssue.title',
        detail: 'newsletters.overview.setup.firstIssue.detail',
    },
};
</script>

<template>
    <section aria-labelledby="newsletter-health-title" class="grid gap-4">
        <header class="flex flex-wrap items-center justify-between gap-3">
            <div>
                <h2 id="newsletter-health-title" class="text-lg font-semibold">
                    {{ t('newsletters.overview.title') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{ t('newsletters.overview.description') }}
                </p>
            </div>
            <Button as-child>
                <Link :href="tabUrl('drafts')">{{ t('newsletters.overview.writeDraft') }}</Link>
            </Button>
        </header>
        <div class="grid min-w-0 gap-4 @md/main:grid-cols-2 @4xl/main:grid-cols-4">
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground">{{
                        t('newsletters.overview.activeSubscribers')
                    }}</CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ analytics.activeSubscribers }}</p>
                    <p>
                        <template v-if="activeShare === null">{{ t('newsletters.overview.noSubscribers') }}</template>
                        <template v-else>{{
                            t('newsletters.overview.subscriberShare', {
                                percent: activeShare,
                                count: analytics.subscribers,
                            })
                        }}</template>
                    </p>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground">{{
                        t('newsletters.overview.acceptedForDelivery')
                    }}</CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ analytics.sent }}</p>
                    <p>
                        <template v-if="sentShare === null">{{ t('newsletters.overview.noDeliveries') }}</template>
                        <template v-else>{{
                            t('newsletters.overview.deliveryShare', { percent: sentShare, count: records })
                        }}</template>
                    </p>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground">{{
                        t('newsletters.overview.needsAttention')
                    }}</CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ needsAttention }}</p>
                    <p>
                        {{
                            t('newsletters.overview.attentionCounts', {
                                uncertain: analytics.uncertain,
                                failed: analytics.failed,
                                pending: analytics.pending,
                            })
                        }}
                    </p>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground">{{
                        t('newsletters.overview.bouncesAndComplaints')
                    }}</CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ providerReports }}</p>
                    <p>
                        {{ analytics.suppressed }}
                        {{ t('newsletters.overview.suppressedDeliveries') }}
                    </p>
                </CardContent>
            </Card>
        </div>
        <p class="text-sm text-muted-foreground">
            {{ t('newsletters.overview.ratesUnavailable') }}
            <Link :href="tabUrl('deliverability')" class="text-brand-red-text underline">{{
                t('newsletters.overview.openDeliverability')
            }}</Link>
        </p>
    </section>
    <section aria-labelledby="newsletter-setup-title" class="max-w-3xl">
        <Card>
            <CardHeader>
                <CardTitle as="h2" id="newsletter-setup-title">{{ t('newsletters.overview.setup.title') }}</CardTitle>
                <CardDescription>
                    <template v-if="remainingSteps === 0">{{ t('newsletters.overview.setup.complete') }}</template>
                    <template v-else>{{
                        t('newsletters.overview.setup.remaining', { remaining: remainingSteps, total: steps.length })
                    }}</template>
                </CardDescription>
            </CardHeader>
            <CardContent>
                <ol class="grid gap-2">
                    <li
                        v-for="step in steps"
                        :key="step.id"
                        class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-3"
                    >
                        <div class="min-w-0">
                            <p class="font-medium">{{ t(stepCopy[step.id].title) }}</p>
                            <p class="text-sm text-muted-foreground">{{ t(stepCopy[step.id].detail) }}</p>
                        </div>
                        <div class="flex items-center gap-2">
                            <Badge :variant="step.done ? 'secondary' : 'outline'">{{
                                step.done ? t('newsletters.overview.setup.done') : t('newsletters.overview.setup.todo')
                            }}</Badge>
                            <Button v-if="!step.done" as-child size="sm" variant="outline">
                                <Link
                                    :href="tabUrl(step.tab)"
                                    :aria-label="`${t('newsletters.overview.setup.open')}: ${t(stepCopy[step.id].title)}`"
                                    >{{ t('newsletters.overview.setup.open') }}</Link
                                >
                            </Button>
                        </div>
                    </li>
                </ol>
            </CardContent>
        </Card>
    </section>
</template>
