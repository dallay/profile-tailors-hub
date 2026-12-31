<script setup lang="ts">
import { computed } from 'vue';
import { Link } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import type { Publication } from '@/components/newsletters/workspace';
import NewsletterIssuePreview from '@/components/newsletters/NewsletterIssuePreview.vue';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

type DeliveryCounts = { sent: number; pending: number; uncertain: number; suppressed: number; failed: number };
type CampaignDetail = {
    id: string;
    subject: string;
    body: string;
    format: 'text' | 'blocks';
    document: unknown;
    preview: { text: string; html: string | null; bytes: number };
    state: 'draft' | 'queued';
    revision: number;
    createdAt: number;
    updatedAt: number;
    deliveries: DeliveryCounts;
    confirmation: {
        at: number;
        by: string | null;
        revision: number;
        recipients: number;
        senderName: string | null;
        senderEmail: string | null;
    } | null;
};

const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    activePublication: Publication;
    campaign: CampaignDetail;
}>();
const { t, locale } = useI18n();

const isDraft = computed(() => props.campaign.state === 'draft');
const listTab = computed(() => (isDraft.value ? 'drafts' : 'issues'));
const listLabel = computed(() => (isDraft.value ? t('newsletters.tabs.drafts') : t('newsletters.tabs.issues')));
const listUrl = computed(
    () => `/w/${props.activeWorkspace.id}/newsletters?publicationId=${props.activePublication.id}&tab=${listTab.value}`,
);
const reviewUrl = computed(
    () =>
        `/w/${props.activeWorkspace.id}/newsletters/campaigns/${props.campaign.id}/review?publicationId=${props.activePublication.id}`,
);
const stateLabel = computed(() => (isDraft.value ? t('newsletters.posts.draft') : t('newsletters.posts.queued')));
const stateVariant = computed(() => (isDraft.value ? 'outline' : 'secondary'));

const formatTime = (seconds: number) =>
    new Intl.DateTimeFormat(locale.value, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(seconds * 1000));

const deliveryRows = computed(() => {
    const counts = props.campaign.deliveries;
    return [
        { id: 'sent', label: t('newsletters.overview.acceptedForDelivery'), value: counts.sent },
        { id: 'pending', label: t('newsletters.overview.pending'), value: counts.pending },
        { id: 'uncertain', label: t('newsletters.overview.uncertain'), value: counts.uncertain },
        { id: 'failed', label: t('newsletters.overview.failed'), value: counts.failed },
        { id: 'suppressed', label: t('newsletters.overview.suppressed'), value: counts.suppressed },
    ];
});
</script>

<template>
    <WorkspaceShell :title="campaign.subject" :section="listLabel">
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink as-child>
                        <Link :href="listUrl">{{ listLabel }}</Link>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage class="max-w-[40ch] truncate">{{ campaign.subject }}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>

        <header class="flex max-w-3xl flex-col gap-2">
            <div class="flex flex-wrap items-center gap-2">
                <h1 class="text-2xl font-semibold break-words">{{ campaign.subject }}</h1>
                <Badge :variant="stateVariant">{{ stateLabel }}</Badge>
            </div>
            <p class="text-sm text-muted-foreground">
                {{ activePublication.name }} · {{ t('newsletters.campaign.revision') }} {{ campaign.revision }}
            </p>
            <div v-if="isDraft">
                <Button as-child>
                    <Link :href="reviewUrl">{{ t('newsletters.campaign.reviewBeforeSending') }}</Link>
                </Button>
            </div>
        </header>

        <div class="grid max-w-3xl gap-4">
            <NewsletterIssuePreview :campaign="campaign" />

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('newsletters.campaign.delivery') }}</CardTitle>
                    <CardDescription v-if="isDraft">{{ t('newsletters.campaign.notSent') }}</CardDescription>
                    <CardDescription v-else>{{ t('newsletters.campaign.uncertainDelivery') }}</CardDescription>
                </CardHeader>
                <CardContent v-if="!isDraft">
                    <dl class="grid grid-cols-2 gap-3 sm:grid-cols-5">
                        <div v-for="row in deliveryRows" :key="row.id" class="rounded-md border p-3">
                            <dt class="text-xs text-muted-foreground">{{ row.label }}</dt>
                            <dd class="text-xl font-semibold tabular-nums">{{ row.value }}</dd>
                        </div>
                    </dl>
                </CardContent>
            </Card>

            <Card v-if="campaign.confirmation">
                <CardHeader>
                    <CardTitle as="h2">{{ t('newsletters.campaign.sendConfirmation') }}</CardTitle>
                    <CardDescription>{{ t('newsletters.campaign.confirmationDescription') }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3 text-sm sm:grid-cols-2" data-testid="newsletter-confirmation">
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.confirmed') }}</dt>
                            <dd>
                                {{ formatTime(campaign.confirmation.at)
                                }}<template v-if="campaign.confirmation.by"> · {{ campaign.confirmation.by }}</template>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.recipients') }}</dt>
                            <dd class="tabular-nums">{{ campaign.confirmation.recipients }}</dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.sender') }}</dt>
                            <dd class="break-words">
                                {{
                                    campaign.confirmation.senderEmail
                                        ? `${campaign.confirmation.senderName} <${campaign.confirmation.senderEmail}>`
                                        : t('newsletters.campaign.platformSender')
                                }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.reviewedRevision') }}</dt>
                            <dd class="tabular-nums">{{ campaign.confirmation.revision }}</dd>
                        </div>
                    </dl>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('newsletters.campaign.history') }}</CardTitle>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-2 text-sm sm:grid-cols-2">
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.created') }}</dt>
                            <dd>{{ formatTime(campaign.createdAt) }}</dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.lastChanged') }}</dt>
                            <dd>{{ formatTime(campaign.updatedAt) }}</dd>
                        </div>
                    </dl>
                </CardContent>
            </Card>
        </div>
    </WorkspaceShell>
</template>
