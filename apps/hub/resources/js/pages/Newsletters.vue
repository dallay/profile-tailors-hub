<script lang="ts" setup>
import { type Component, computed, ref } from 'vue';
import { Form, router, usePage } from '@inertiajs/vue3';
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
import { t } from '@/lib/locale';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
import type { NewsletterTab } from '@/lib/application-navigation';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

const props = defineProps<NewsletterPageProps>();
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
const pageTitles: Record<NewsletterTab, [string, string]> = {
    overview: ['Overview', 'Resumen'],
    issues: ['Issues', 'Ediciones'],
    drafts: ['Drafts', 'Borradores'],
    templates: ['Templates', 'Plantillas'],
    subscribers: ['Subscribers', 'Suscriptores'],
    segments: ['Segments', 'Segmentos'],
    forms: ['Forms', 'Formularios'],
    workflows: ['Workflows', 'Flujos de trabajo'],
    sequences: ['Sequences', 'Secuencias'],
    pages: ['Pages', 'Páginas'],
    appearance: ['Appearance', 'Apariencia'],
    recommendations: ['Recommendations', 'Recomendaciones'],
    referrals: ['Referrals', 'Referidos'],
    sending: ['Sending', 'Envío'],
    domains: ['Domains', 'Dominios'],
    analytics: ['Analytics', 'Analítica'],
    deliverability: ['Deliverability', 'Entregabilidad'],
};
const pageTitle = computed(() => t(...pageTitles[tab.value]));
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
        campaign_queued: t('Campaign queued.', 'Campaña puesta en cola.'),
        campaign_saved: t('Draft saved.', 'Borrador guardado.'),
        subscriber_added: t('Subscriber added.', 'Suscriptor añadido.'),
        subscriber_unsubscribed: t('Subscriber unsubscribed.', 'Suscriptor dado de baja.'),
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
                    {{ t('Manage newsletters for ', 'Administra los boletines de ') }}{{ activeWorkspace.name }} ·
                    {{ activePublication.name }}
                </p>
            </div>
            <div class="flex flex-wrap items-end gap-2">
                <Field>
                    <FieldLabel
                        id="newsletter-publication-label"
                        :text="t('Publication', 'Publicación')"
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
                    >{{ t('New publication', 'Nueva publicación') }}
                </Button>
            </div>
        </header>
        <Dialog v-model:open="createPublicationOpen">
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{{ t('New publication', 'Nueva publicación') }}</DialogTitle>
                    <DialogDescription
                        >{{
                            t(
                                'Create a separate newsletter audience and issue space.',
                                'Crea un espacio separado para suscriptores y ediciones.',
                            )
                        }}
                    </DialogDescription>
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
                            :text="t('Publication name', 'Nombre de la publicación')"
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
                    <Button :disabled="processing" type="submit"
                        >{{ t('Create publication', 'Crear publicación') }}
                    </Button>
                </Form>
            </DialogContent>
        </Dialog>
        <p v-if="mailDriver === 'log'" class="rounded-lg border p-4 text-sm">
            {{
                t(
                    'Email delivery is in log-only mode. Newsletter messages are not sent to subscribers.',
                    'El envío de correo está en modo de solo registro. Los mensajes del boletín no se envían a los suscriptores.',
                )
            }}
        </p>
        <p class="rounded-lg border p-4 text-sm">
            {{
                t(
                    'Each publication has its own issues, subscribers, and consent records.',
                    'Cada publicación tiene sus propias ediciones, suscriptores y registros de consentimiento.',
                )
            }}
        </p>
        <output v-if="feedback" class="text-sm text-muted-foreground">{{ feedback }}</output>
        <p v-if="formError" class="text-sm text-destructive" role="alert">{{ formError }}</p>
        <!-- Screen-local state, such as an open dialog's fields, belongs to one publication. -->
        <component :is="screen" :key="activePublication.id" />
        <p class="text-xs text-muted-foreground">
            {{ t('Each list shows up to 50 records per page.', 'Cada lista muestra hasta 50 registros por página.') }}
        </p>
    </WorkspaceShell>
</template>
