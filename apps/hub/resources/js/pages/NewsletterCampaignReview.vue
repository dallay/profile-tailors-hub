<script lang="ts" setup>
import { computed, ref } from 'vue';
import { Link, useForm } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import NewsletterIssuePreview from '@/components/newsletters/NewsletterIssuePreview.vue';
import type { Publication } from '@/components/newsletters/workspace';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

type Step = 'content' | 'audience' | 'sender';
type Check = { code: string; step: Step };
type Review = {
    revision: number;
    recipients: number;
    sender: { fromName: string; fromEmail: string; domainName: string; domainStatus: string } | null;
    blockers: Check[];
    recommendations: Check[];
    /** The server's sealed record of this review; only owners get one, and sending needs it. */
    token: string | null;
};

const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    activePublication: Publication;
    campaign: {
        id: string;
        subject: string;
        format: 'text' | 'blocks';
        preview: { text: string; html: string | null; bytes: number };
        revision: number;
    };
    review: Review;
}>();
const { t, locale } = useI18n();

const isOwner = computed(() => props.activeWorkspace.role === 'owner');
const base = computed(() => `/w/${props.activeWorkspace.id}/newsletters`);
const listUrl = (tab: string) => `${base.value}?publicationId=${props.activePublication.id}&tab=${tab}`;
const detailUrl = computed(() => `${base.value}/campaigns/${props.campaign.id}`);

/** Where each finding is fixed. */
const stepTabs: Record<Step, string> = { content: 'drafts', audience: 'subscribers', sender: 'sending' };
const stepLabels: Record<Step, string> = {
    content: 'newsletters.campaignReview.steps.content',
    audience: 'newsletters.campaignReview.steps.audience',
    sender: 'newsletters.campaignReview.steps.sender',
};
type Copy = { title: string; detail: string };
const checkCopy: Record<string, Copy> = {
    no_recipients: {
        title: 'newsletters.campaignReview.checks.noRecipients.title',
        detail: 'newsletters.campaignReview.checks.noRecipients.detail',
    },
    sender_unverified: {
        title: 'newsletters.campaignReview.checks.senderUnverified.title',
        detail: 'newsletters.campaignReview.checks.senderUnverified.detail',
    },
    platform_sender: {
        title: 'newsletters.campaignReview.checks.platformSender.title',
        detail: 'newsletters.campaignReview.checks.platformSender.detail',
    },
    large_email: {
        title: 'newsletters.campaignReview.checks.largeEmail.title',
        detail: 'newsletters.campaignReview.checks.largeEmail.detail',
    },
};
const titleOf = (check: Check) => (checkCopy[check.code] ? t(checkCopy[check.code].title) : check.code);
const detailOf = (check: Check) => (checkCopy[check.code] ? t(checkCopy[check.code].detail) : '');

const hasBlockers = computed(() => props.review.blockers.length > 0);
const formatNumber = (value: number) => new Intl.NumberFormat(locale.value).format(value);
/** Under 1 KB a rounded kilobyte figure would read as 0, so small messages show bytes. */
const formatSize = (bytes: number) =>
    bytes < 1000
        ? t('newsletters.campaignReview.bytes', { count: formatNumber(bytes) })
        : t('newsletters.campaignReview.kilobytes', {
              size: new Intl.NumberFormat(locale.value, { maximumFractionDigits: 1 }).format(bytes / 1000),
          });
const senderLabel = computed(() =>
    props.review.sender
        ? `${props.review.sender.fromName} <${props.review.sender.fromEmail}>`
        : t('newsletters.campaign.platformSender'),
);
const domainStatus = computed(() => {
    const status = props.review.sender?.domainStatus;
    if (!status) return '';
    return status === 'verified'
        ? t('newsletters.campaignReview.domainVerified')
        : t('newsletters.campaignReview.domainNotVerified');
});

const understood = ref(false);
const form = useForm({ revision: props.review.revision, review: props.review.token ?? '', acknowledged: false });
const sendUrl = computed(
    () => `${base.value}/campaigns/${props.campaign.id}/send?publicationId=${props.activePublication.id}&tab=issues`,
);
const canSend = computed(
    () => isOwner.value && props.review.token !== null && !hasBlockers.value && understood.value && !form.processing,
);
/** The server is the judge: a blocker found at confirmation or a changed draft comes back as an error. */
const sendError = computed(() => {
    const errors = form.errors as { review?: string; newsletter?: string };
    if (errors.review) return t('newsletters.campaignReview.blockerError');
    if (errors.newsletter) return t('newsletters.campaignReview.outdatedError');
    return '';
});

function send() {
    if (!canSend.value) return;
    // Always the review now on screen: after a refusal the page reloads with a fresh one.
    form.revision = props.review.revision;
    form.review = props.review.token ?? '';
    form.acknowledged = understood.value;
    form.post(sendUrl.value, {
        preserveScroll: true,
        onError: () => {
            understood.value = false;
        },
    });
}
</script>

<template>
    <WorkspaceShell :title="t('newsletters.campaign.reviewBeforeSending')" :section="t('newsletters.tabs.drafts')">
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink as-child>
                        <Link :href="listUrl('drafts')">{{ t('newsletters.tabs.drafts') }}</Link>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink as-child>
                        <Link :href="detailUrl" class="max-w-[32ch] truncate">{{ campaign.subject }}</Link>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>{{ t('newsletters.campaignReview.review') }}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>

        <header class="flex max-w-3xl flex-col gap-1">
            <h1 class="text-2xl font-semibold">{{ t('newsletters.campaign.reviewBeforeSending') }}</h1>
            <p class="text-sm break-words text-muted-foreground">
                {{ campaign.subject }} · {{ activePublication.name }} · {{ t('newsletters.campaign.revision') }}
                {{ review.revision }}
            </p>
        </header>

        <div class="grid max-w-3xl gap-4">
            <section v-if="hasBlockers" class="grid gap-2" aria-labelledby="newsletter-review-blockers">
                <h2
                    id="newsletter-review-blockers"
                    class="text-sm font-semibold tracking-wide text-amber-800 uppercase dark:text-amber-300"
                >
                    {{ t('newsletters.campaignReview.blockers') }}
                </h2>
                <Alert
                    v-for="check in review.blockers"
                    :key="check.code"
                    :data-check="check.code"
                    class="border-amber-300 bg-amber-50 text-amber-950 dark:border-amber-700 dark:bg-amber-950/40 dark:text-amber-100"
                >
                    <AlertTitle>{{ titleOf(check) }}</AlertTitle>
                    <AlertDescription class="text-current">
                        <p>{{ detailOf(check) }}</p>
                        <Link :href="listUrl(stepTabs[check.step])" class="font-medium underline underline-offset-4">{{
                            t(stepLabels[check.step])
                        }}</Link>
                    </AlertDescription>
                </Alert>
            </section>

            <section
                v-if="review.recommendations.length"
                class="grid gap-2"
                aria-labelledby="newsletter-review-recommendations"
            >
                <h2
                    id="newsletter-review-recommendations"
                    class="text-sm font-semibold tracking-wide text-sky-800 uppercase dark:text-sky-300"
                >
                    {{ t('newsletters.campaignReview.recommendations') }}
                </h2>
                <Alert
                    v-for="check in review.recommendations"
                    :key="check.code"
                    :data-check="check.code"
                    class="border-sky-300 bg-sky-50 text-sky-950 dark:border-sky-700 dark:bg-sky-950/40 dark:text-sky-100"
                >
                    <AlertTitle>{{ titleOf(check) }}</AlertTitle>
                    <AlertDescription class="text-current">
                        <p>{{ detailOf(check) }}</p>
                        <Link :href="listUrl(stepTabs[check.step])" class="font-medium underline underline-offset-4">{{
                            t(stepLabels[check.step])
                        }}</Link>
                    </AlertDescription>
                </Alert>
            </section>

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('newsletters.campaignReview.summary') }}</CardTitle>
                    <CardDescription>{{ t('newsletters.campaignReview.summaryDescription') }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3 text-sm sm:grid-cols-2" data-testid="newsletter-review-summary">
                        <div>
                            <dt class="text-muted-foreground">
                                {{ t('newsletters.campaignReview.recipientsEstimate') }}
                            </dt>
                            <dd class="text-xl font-semibold tabular-nums">{{ formatNumber(review.recipients) }}</dd>
                            <dd class="text-xs text-muted-foreground">
                                {{ t('newsletters.campaignReview.recipientsDescription') }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaign.sender') }}</dt>
                            <dd class="break-words">{{ senderLabel }}</dd>
                            <dd v-if="domainStatus" class="text-xs text-muted-foreground">{{ domainStatus }}</dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.campaignReview.format') }}</dt>
                            <dd>
                                {{
                                    campaign.format === 'blocks'
                                        ? t('newsletters.campaignReview.blocksFormat')
                                        : t('newsletters.preview.plainText')
                                }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('newsletters.preview.emailSize') }}</dt>
                            <dd class="tabular-nums">{{ formatSize(campaign.preview.bytes) }}</dd>
                        </div>
                    </dl>
                    <p class="mt-3 text-sm text-muted-foreground">
                        {{ t('newsletters.campaignReview.unsubscribeHeader') }}
                    </p>
                </CardContent>
            </Card>

            <NewsletterIssuePreview :campaign="campaign" />

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('newsletters.campaignReview.send') }}</CardTitle>
                    <CardDescription v-if="!isOwner">{{ t('newsletters.campaignReview.ownerOnly') }}</CardDescription>
                    <CardDescription v-else-if="hasBlockers">{{
                        t('newsletters.campaignReview.resolveBlockers')
                    }}</CardDescription>
                    <CardDescription v-else>{{ t('newsletters.campaignReview.sendWarning') }}</CardDescription>
                </CardHeader>
                <CardContent v-if="isOwner" class="grid gap-3">
                    <div class="flex items-start gap-2">
                        <Checkbox
                            id="newsletter-review-understood"
                            v-model="understood"
                            :disabled="hasBlockers || form.processing"
                        />
                        <Label for="newsletter-review-understood" class="leading-snug font-normal">
                            {{
                                t('newsletters.campaignReview.acknowledgement', {
                                    subject: campaign.subject,
                                    sender: senderLabel,
                                    recipients: formatNumber(review.recipients),
                                })
                            }}
                        </Label>
                    </div>
                    <p v-if="sendError" role="alert" class="text-sm text-destructive">{{ sendError }}</p>
                    <div class="flex flex-wrap gap-2">
                        <Button type="button" :disabled="!canSend" @click="send">{{
                            t('newsletters.campaignReview.sendNow')
                        }}</Button>
                        <Button as-child variant="outline">
                            <Link :href="detailUrl">{{ t('newsletters.campaignReview.backToIssue') }}</Link>
                        </Button>
                    </div>
                </CardContent>
            </Card>
        </div>
    </WorkspaceShell>
</template>
