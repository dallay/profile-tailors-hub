<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionEmptyState, { type EmptyStateAction } from '@/components/ActionEmptyState.vue';
import WorkspaceTour from '@/components/dashboard/WorkspaceTour.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

type SuiteProduct = 'social' | 'newsletters' | 'links' | 'feedback';
type AttentionItem =
    | {
          id: string;
          product: 'social';
          kind: 'failed' | 'uncertain' | 'linkedin_disconnected' | 'threads_disconnected';
          network?: 'linkedin' | 'threads';
          count: number;
          href: string;
      }
    | {
          id: string;
          product: 'newsletters';
          kind: 'failed' | 'uncertain';
          count: number;
          href: string;
      };
type UpcomingItem = {
    id: string;
    product: 'social';
    title: string;
    scheduledAt: number;
    timeZone: string | null;
    href: string;
};
type DraftSummary = { id: string; product: 'social' | 'newsletters'; title: string; href: string };
type ProductMetric = {
    id: 'social-published' | 'newsletter-sent' | 'links-clicks';
    product: 'social' | 'newsletters' | 'links';
    value: number;
    period: 'last_7_days' | 'all_time';
};
type QuickAction = {
    id: 'new-social-post' | 'new-newsletter' | 'create-link' | 'open-feedback';
    product: SuiteProduct;
    href: string;
};

const props = defineProps<{
    tourAccountId: string;
    activeWorkspace: { id: string; name: string; role: string };
    overview: {
        memberCount: number;
        pendingInvites: number | null;
        recentActivity: { eventId: string; action: string; occurredAt: number }[];
        suite: {
            attention: AttentionItem[];
            upcoming: UpcomingItem[];
            drafts: DraftSummary[];
            performance: ProductMetric[];
            quickActions: QuickAction[];
        };
    };
}>();
const { t, locale } = useI18n();

const actions: Record<string, string> = {
    subscriber_added: 'dashboard.activity.subscriberAdded',
    subscriber_unsubscribed: 'dashboard.activity.subscriberUnsubscribed',
    newsletter_draft_saved: 'dashboard.activity.newsletterDraftSaved',
    created: 'dashboard.activity.created',
    renamed: 'dashboard.activity.renamed',
    member_removed: 'dashboard.activity.memberRemoved',
    ownership_transferred: 'dashboard.activity.ownershipTransferred',
    member_left: 'dashboard.activity.memberLeft',
    archived: 'dashboard.activity.archived',
    recovered: 'dashboard.activity.recovered',
    invitation_issued: 'dashboard.activity.invitationIssued',
    invitation_accepted: 'dashboard.activity.invitationAccepted',
    invitation_revoked: 'dashboard.activity.invitationRevoked',
    account_registered: 'dashboard.activity.accountRegistered',
};

const productLabels: Record<SuiteProduct, string> = {
    social: 'dashboard.products.social',
    newsletters: 'dashboard.products.newsletters',
    links: 'dashboard.products.links',
    feedback: 'dashboard.products.feedback',
};
const attentionLabels: Record<
    | 'social:failed'
    | 'social:uncertain'
    | 'social:linkedin_disconnected'
    | 'social:threads_disconnected'
    | 'newsletters:failed'
    | 'newsletters:uncertain',
    string
> = {
    'social:failed': 'dashboard.attention.socialFailed',
    'social:uncertain': 'dashboard.attention.socialUncertain',
    'social:linkedin_disconnected': 'dashboard.attention.linkedinDisconnected',
    'social:threads_disconnected': 'dashboard.attention.threadsDisconnected',
    'newsletters:failed': 'dashboard.attention.newsletterFailed',
    'newsletters:uncertain': 'dashboard.attention.newsletterUncertain',
};
const metricLabels: Record<ProductMetric['id'], string> = {
    'social-published': 'dashboard.metrics.socialPublished',
    'newsletter-sent': 'dashboard.metrics.newsletterSent',
    'links-clicks': 'dashboard.metrics.linksClicks',
};
const quickActionLabels: Record<QuickAction['id'], string> = {
    'new-social-post': 'dashboard.quickActions.createSocialPost',
    'new-newsletter': 'dashboard.quickActions.createNewsletter',
    'create-link': 'dashboard.quickActions.createShortLink',
    'open-feedback': 'dashboard.quickActions.openFeedback',
};

const dateFormat = computed(() => new Intl.DateTimeFormat(locale.value, { dateStyle: 'medium', timeStyle: 'short' }));
function formatActivityTime(timestamp: number) {
    return dateFormat.value.format(new Date(timestamp * 1000));
}
function activityLabel(action: string) {
    const labels = actions[action];
    return labels ? t(labels) : t('dashboard.activity.fallback');
}
function productLabel(product: SuiteProduct) {
    return t(productLabels[product]);
}
function attentionLabel(item: AttentionItem) {
    if (item.product !== 'social') return t(attentionLabels[`newsletters:${item.kind}`]);
    const label = t(attentionLabels[`social:${item.kind}`]);
    return item.network ? `${label} · ${item.network === 'threads' ? 'Threads' : 'LinkedIn'}` : label;
}
function metricLabel(metric: ProductMetric) {
    return t(metricLabels[metric.id]);
}
function metricPeriod(period: ProductMetric['period']) {
    return period === 'last_7_days' ? t('dashboard.metrics.lastSevenDays') : t('dashboard.metrics.allTime');
}
function quickActionLabel(action: QuickAction) {
    return t(quickActionLabels[action.id]);
}
function quickActionHref(id: QuickAction['id']): string | undefined {
    return props.overview.suite.quickActions.find((action) => action.id === id)?.href;
}
function linkAction(id: QuickAction['id'], label: string): EmptyStateAction[] {
    const href = quickActionHref(id);
    return href ? [{ label: t(label), href }] : [];
}
const upcomingEmptyActions = computed<EmptyStateAction[]>(() =>
    linkAction('new-social-post', 'dashboard.emptyActions.schedulePost'),
);
const draftsEmptyActions = computed<EmptyStateAction[]>(() => [
    ...linkAction('new-social-post', 'dashboard.emptyActions.newSocialPost'),
    ...linkAction('new-newsletter', 'dashboard.emptyActions.newNewsletter'),
]);
const performanceEmptyActions = computed<EmptyStateAction[]>(() => [
    ...linkAction('create-link', 'dashboard.emptyActions.createShortLink'),
    ...linkAction('new-social-post', 'dashboard.emptyActions.createSocialPost'),
]);
function formatScheduledTime(timestamp: number, timeZone: string | null) {
    const options: Intl.DateTimeFormatOptions = { dateStyle: 'medium', timeStyle: 'short' };
    if (timeZone) options.timeZone = timeZone;
    return new Intl.DateTimeFormat(locale.value, options).format(new Date(timestamp * 1000));
}
</script>

<template>
    <WorkspaceShell :title="t('dashboard.title')">
        <template #toolbar>
            <div class="flex flex-wrap items-center gap-2">
                <WorkspaceTour :account-id="tourAccountId" />
            </div>
        </template>

        <header class="flex flex-col gap-1">
            <h1 class="text-2xl font-semibold tracking-tight">{{ t('dashboard.overview.title') }}</h1>
            <p data-workspace-tour="workspace" class="text-sm text-muted-foreground">
                {{ activeWorkspace.name }} ·
                {{ t('dashboard.overview.subtitle') }}
            </p>
        </header>

        <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
            <article>
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle as="h2">{{ t('dashboard.attention.title') }}</CardTitle>
                        <CardDescription>{{ t('dashboard.attention.description') }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ActionEmptyState
                            v-if="!overview.suite.attention.length"
                            :title="t('dashboard.attention.emptyTitle')"
                            :description="t('dashboard.attention.emptyDescription')"
                        />
                        <ul v-else class="grid gap-2">
                            <li v-for="item in overview.suite.attention" :key="item.id">
                                <Link
                                    :href="item.href"
                                    class="flex items-center justify-between gap-3 rounded-md border p-3 hover:bg-muted"
                                >
                                    <span>{{ attentionLabel(item) }}</span>
                                    <Badge variant="secondary">{{ item.count }}</Badge>
                                </Link>
                            </li>
                        </ul>
                    </CardContent>
                </Card>
            </article>

            <article>
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle as="h2">{{ t('dashboard.upcoming.title') }}</CardTitle>
                        <CardDescription>{{ t('dashboard.upcoming.description') }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ActionEmptyState
                            v-if="!overview.suite.upcoming.length"
                            :title="t('dashboard.upcoming.emptyTitle')"
                            :description="t('dashboard.upcoming.emptyDescription')"
                            :actions="upcomingEmptyActions"
                        />
                        <ul v-else class="grid gap-2">
                            <li v-for="item in overview.suite.upcoming" :key="item.id">
                                <Link :href="item.href" class="grid gap-1 rounded-md border p-3 hover:bg-muted">
                                    <span class="font-medium">{{ item.title }}</span>
                                    <time
                                        class="text-sm text-muted-foreground"
                                        :datetime="new Date(item.scheduledAt * 1000).toISOString()"
                                    >
                                        {{ formatScheduledTime(item.scheduledAt, item.timeZone) }}
                                    </time>
                                </Link>
                            </li>
                        </ul>
                    </CardContent>
                </Card>
            </article>

            <article>
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle as="h2">{{ t('dashboard.drafts.title') }}</CardTitle>
                        <CardDescription>{{ t('dashboard.drafts.description') }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ActionEmptyState
                            v-if="!overview.suite.drafts.length"
                            :title="t('dashboard.drafts.emptyTitle')"
                            :description="t('dashboard.drafts.emptyDescription')"
                            :actions="draftsEmptyActions"
                        />
                        <ul v-else class="grid gap-2">
                            <li v-for="draft in overview.suite.drafts" :key="draft.id">
                                <Link
                                    :href="draft.href"
                                    class="flex items-center justify-between gap-3 rounded-md border p-3 hover:bg-muted"
                                >
                                    <span class="min-w-0 truncate font-medium">{{ draft.title }}</span>
                                    <Badge variant="outline">{{ productLabel(draft.product) }}</Badge>
                                </Link>
                            </li>
                        </ul>
                    </CardContent>
                </Card>
            </article>

            <article>
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle as="h2">{{ t('dashboard.performance.title') }}</CardTitle>
                        <CardDescription>{{ t('dashboard.performance.description') }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ActionEmptyState
                            v-if="!overview.suite.performance.length"
                            :title="t('dashboard.performance.emptyTitle')"
                            :description="t('dashboard.performance.emptyDescription')"
                            :actions="performanceEmptyActions"
                        />
                        <dl v-else class="grid gap-4 sm:grid-cols-2">
                            <div
                                v-for="metric in overview.suite.performance"
                                :key="metric.id"
                                class="rounded-md border p-3"
                            >
                                <dt class="text-sm text-muted-foreground">{{ metricLabel(metric) }}</dt>
                                <dd class="mt-1 text-2xl font-semibold tabular-nums">{{ metric.value }}</dd>
                                <dd class="mt-1 text-xs text-muted-foreground">
                                    {{ metricPeriod(metric.period) }}
                                </dd>
                            </div>
                        </dl>
                    </CardContent>
                </Card>
            </article>
        </div>

        <div class="grid gap-3">
            <h2 id="quick-actions-title" class="text-lg font-semibold">
                {{ t('dashboard.quickActions.title') }}
            </h2>
            <ul class="grid gap-2 sm:grid-cols-2 @4xl/main:grid-cols-4">
                <li v-for="action in overview.suite.quickActions" :key="action.id">
                    <Button as-child variant="outline" class="w-full justify-start">
                        <Link
                            :href="action.href"
                            :data-workspace-tour="action.id === 'new-social-post' ? 'publishing' : undefined"
                            >{{ quickActionLabel(action) }}</Link
                        >
                    </Button>
                </li>
            </ul>
        </div>

        <div class="grid gap-4">
            <h2 id="workspace-metrics-title" class="text-lg font-semibold">
                {{ t('dashboard.workspaceContext.title') }}
            </h2>
            <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4">
                <article>
                    <Card class="bg-gradient-to-t from-primary/5 to-card">
                        <CardHeader>
                            <CardDescription>{{ t('dashboard.workspaceContext.members') }}</CardDescription>
                            <CardTitle class="text-3xl tabular-nums">{{ overview.memberCount }}</CardTitle>
                        </CardHeader>
                        <CardFooter class="text-sm text-muted-foreground">{{
                            t('dashboard.workspaceContext.peopleWithAccess')
                        }}</CardFooter>
                    </Card>
                </article>
                <article v-if="overview.pendingInvites !== null">
                    <Card class="bg-gradient-to-t from-primary/5 to-card">
                        <CardHeader>
                            <CardDescription>{{ t('dashboard.workspaceContext.openInvitations') }}</CardDescription>
                            <CardTitle class="text-3xl tabular-nums">{{ overview.pendingInvites }}</CardTitle>
                        </CardHeader>
                        <CardFooter class="text-sm text-muted-foreground">{{
                            t('dashboard.workspaceContext.waitingForResponse')
                        }}</CardFooter>
                    </Card>
                </article>
                <article>
                    <Card class="bg-gradient-to-t from-primary/5 to-card">
                        <CardHeader>
                            <CardDescription>{{ t('dashboard.workspaceContext.recentEvents') }}</CardDescription>
                            <CardTitle class="text-3xl tabular-nums">{{ overview.recentActivity.length }}</CardTitle>
                        </CardHeader>
                        <CardFooter class="text-sm text-muted-foreground">{{
                            t('dashboard.workspaceContext.activityBelow')
                        }}</CardFooter>
                    </Card>
                </article>
                <article>
                    <Card class="bg-gradient-to-t from-primary/5 to-card">
                        <CardHeader>
                            <CardDescription>{{ t('dashboard.workspaceContext.yourRole') }}</CardDescription>
                            <CardTitle class="text-3xl capitalize">{{
                                activeWorkspace.role === 'owner'
                                    ? t('common.workspaceRoles.owner')
                                    : t('common.workspaceRoles.member')
                            }}</CardTitle>
                        </CardHeader>
                        <CardFooter class="text-sm text-muted-foreground">{{
                            t('dashboard.workspaceContext.inThisWorkspace')
                        }}</CardFooter>
                    </Card>
                </article>
            </div>
        </div>

        <article>
            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('dashboard.recentActivity.title') }}</CardTitle>
                    <CardDescription>{{ t('dashboard.recentActivity.description') }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <Table v-if="overview.recentActivity.length">
                        <TableHeader>
                            <TableRow>
                                <TableHead>{{ t('dashboard.recentActivity.activity') }}</TableHead>
                                <TableHead>{{ t('dashboard.recentActivity.time') }}</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow v-for="event in overview.recentActivity" :key="event.eventId">
                                <TableCell>{{ activityLabel(event.action) }}</TableCell>
                                <TableCell class="text-muted-foreground">
                                    <time :datetime="new Date(event.occurredAt * 1000).toISOString()">{{
                                        formatActivityTime(event.occurredAt)
                                    }}</time>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                    <Empty v-else>
                        <EmptyHeader>
                            <EmptyTitle>{{ t('dashboard.recentActivity.emptyTitle') }}</EmptyTitle>
                            <EmptyDescription>{{ t('dashboard.recentActivity.emptyDescription') }}</EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                </CardContent>
            </Card>
        </article>
    </WorkspaceShell>
</template>
