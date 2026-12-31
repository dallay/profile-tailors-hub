<script lang="ts" setup>
import { type Component, computed, ref } from 'vue';
import { Form, router, usePage } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import NewsletterAnalytics from '@/components/newsletters/NewsletterAnalytics.vue';
import NewsletterAppearance from '@/components/newsletters/NewsletterAppearance.vue';
import NewsletterArchivePages from '@/components/newsletters/NewsletterArchivePages.vue';
import NewsletterDeliverability from '@/components/newsletters/NewsletterDeliverability.vue';
import NewsletterDomains from '@/components/newsletters/NewsletterDomains.vue';
import NewsletterForms from '@/components/newsletters/NewsletterForms.vue';
import NewsletterOverview from '@/components/newsletters/NewsletterOverview.vue';
import NewsletterPosts from '@/components/newsletters/NewsletterPosts.vue';
import NewsletterRecommendations from '@/components/newsletters/NewsletterRecommendations.vue';
import NewsletterReferrals from '@/components/newsletters/NewsletterReferrals.vue';
import NewsletterSegments from '@/components/newsletters/NewsletterSegments.vue';
import NewsletterSending from '@/components/newsletters/NewsletterSending.vue';
import NewsletterSequences from '@/components/newsletters/NewsletterSequences.vue';
import NewsletterSubscribers from '@/components/newsletters/NewsletterSubscribers.vue';
import NewsletterTemplates from '@/components/newsletters/NewsletterTemplates.vue';
import NewsletterWorkflows from '@/components/newsletters/NewsletterWorkflows.vue';
import {
    createNewsletterWorkspace,
    type NewsletterPageProps,
    provideNewsletterWorkspace,
} from '@/components/newsletters/workspace';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
import type { NewsletterTab } from '@/lib/application-navigation';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

const props = defineProps<NewsletterPageProps>();
const { t } = useI18n();
const workspace = createNewsletterWorkspace(props);
provideNewsletterWorkspace(workspace);
const { path, tab, isOwner, busy, loadError, campaignForm, subscriberForm, sendForm, actionForm } = workspace;
const page = usePage();

// Issues and Drafts share one screen so a draft being written survives the switch between them.
const screens: Record<NewsletterTab, Component> = {
    overview: NewsletterOverview,
    issues: NewsletterPosts,
    drafts: NewsletterPosts,
    templates: NewsletterTemplates,
    subscribers: NewsletterSubscribers,
    segments: NewsletterSegments,
    forms: NewsletterForms,
    workflows: NewsletterWorkflows,
    sequences: NewsletterSequences,
    pages: NewsletterArchivePages,
    appearance: NewsletterAppearance,
    recommendations: NewsletterRecommendations,
    referrals: NewsletterReferrals,
    sending: NewsletterSending,
    domains: NewsletterDomains,
    analytics: NewsletterAnalytics,
    deliverability: NewsletterDeliverability,
};
const pageTitles: Record<NewsletterTab, string> = {
    overview: 'newsletters.tabs.overview',
    issues: 'newsletters.tabs.issues',
    drafts: 'newsletters.tabs.drafts',
    templates: 'newsletters.tabs.templates',
    subscribers: 'newsletters.tabs.subscribers',
    segments: 'newsletters.tabs.segments',
    forms: 'newsletters.tabs.forms',
    workflows: 'newsletters.tabs.workflows',
    sequences: 'newsletters.tabs.sequences',
    pages: 'newsletters.tabs.pages',
    appearance: 'newsletters.tabs.appearance',
    recommendations: 'newsletters.tabs.recommendations',
    referrals: 'newsletters.tabs.referrals',
    sending: 'newsletters.tabs.sending',
    domains: 'newsletters.tabs.domains',
    analytics: 'newsletters.tabs.analytics',
    deliverability: 'newsletters.tabs.deliverability',
};
const pageTitle = computed(() => t(pageTitles[tab.value]));
const screen = computed(() => screens[tab.value]);
const createPublicationOpen = ref(false);

function switchPublication(event: Event) {
    if (busy.value || !(event.currentTarget instanceof HTMLSelectElement)) return;
    const publicationId = event.currentTarget.value;
    if (
        publicationId === props.activePublication.id ||
        !props.publications.some((publication) => publication.id === publicationId)
    )
        return;
    router.get(
        path,
        {
            publicationId: String(publicationId),
            subscribers_page: '1',
            campaigns_page: '1',
            tab: tab.value,
        },
        { preserveState: true, preserveScroll: true },
    );
}

// Only the campaign and subscriber handlers flash a success code; other screens confirm inline.
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    if (!flash) return undefined;
    const messages: Partial<Record<typeof flash.code, string>> = {
        campaign_queued: t('newsletters.flash.campaignQueued'),
        campaign_saved: t('newsletters.flash.campaignSaved'),
        subscriber_added: t('newsletters.flash.subscriberAdded'),
        subscriber_unsubscribed: t('newsletters.flash.subscriberUnsubscribed'),
    };
    return messages[flash.code];
});

function newsletterError(errors: object) {
    return (errors as { newsletter?: string }).newsletter;
}

const formError = computed(
    () =>
        loadError.value ||
        newsletterError(campaignForm.errors) ||
        newsletterError(subscriberForm.errors) ||
        newsletterError(sendForm.errors) ||
        newsletterError(actionForm.errors),
);
</script>
<template>
    <WorkspaceShell :title="pageTitle">
        <header class="flex flex-wrap items-end justify-between gap-4">
            <div>
                <h1 class="text-2xl font-semibold">{{ pageTitle }}</h1>
                <p class="mt-1 text-sm text-muted-foreground">
                    {{
                        t('newsletters.workspaceDescription', {
                            workspace: activeWorkspace.name,
                            publication: activePublication.name,
                        })
                    }}
                </p>
            </div>
            <div class="flex flex-wrap items-end gap-2">
                <Field>
                    <FieldLabel
                        id="newsletter-publication-label"
                        :text="t('newsletters.publication')"
                        for="newsletter-publication"
                    />
                    <select
                        id="newsletter-publication"
                        :disabled="busy"
                        :value="String(activePublication.id)"
                        aria-labelledby="newsletter-publication-label"
                        class="border-input bg-background text-foreground focus-visible:border-ring focus-visible:ring-ring/50 h-8 min-w-52 rounded-lg border px-2.5 text-sm outline-none focus-visible:ring-3"
                        @change="switchPublication"
                    >
                        <option
                            v-for="publication in publications"
                            :key="publication.id"
                            :value="String(publication.id)"
                        >
                            {{ publication.name }}
                        </option>
                    </select>
                </Field>
                <Button v-if="isOwner" :disabled="busy" type="button" @click="createPublicationOpen = true"
                    >{{ t('newsletters.newPublication') }}
                </Button>
            </div>
        </header>
        <Dialog v-model:open="createPublicationOpen">
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{{ t('newsletters.newPublication') }}</DialogTitle>
                    <DialogDescription>{{ t('newsletters.createPublicationDescription') }} </DialogDescription>
                </DialogHeader>
                <Form
                    v-slot="{ errors, processing }"
                    :action="path + '/publications'"
                    class="grid gap-4"
                    method="post"
                    @success="createPublicationOpen = false"
                >
                    <Field :data-invalid="errors.name ? 'true' : undefined">
                        <FieldLabel
                            id="publication-name-label"
                            :text="t('newsletters.publicationName')"
                            for="publication-name"
                        />
                        <Input
                            id="publication-name"
                            :aria-invalid="Boolean(errors.name)"
                            :disabled="processing"
                            aria-labelledby="publication-name-label"
                            maxlength="120"
                            name="name"
                            required
                        />
                        <FieldError v-if="errors.name" :errors="[errors.name]" />
                    </Field>
                    <Button :disabled="processing" type="submit">{{ t('newsletters.createPublication') }} </Button>
                </Form>
            </DialogContent>
        </Dialog>
        <p v-if="mailDriver === 'log'" class="rounded-lg border p-4 text-sm">
            {{ t('newsletters.logOnlyWarning') }}
        </p>
        <p class="rounded-lg border p-4 text-sm">
            {{ t('newsletters.publicationIsolation') }}
        </p>
        <output v-if="feedback" class="text-sm text-muted-foreground">{{ feedback }}</output>
        <p v-if="formError" class="text-sm text-destructive" role="alert">{{ formError }}</p>
        <!-- Screen-local state, such as an open dialog's fields, belongs to one publication. -->
        <component :is="screen" :key="activePublication.id" />
        <p class="text-xs text-muted-foreground">
            {{ t('newsletters.pageSize') }}
        </p>
    </WorkspaceShell>
</template>
