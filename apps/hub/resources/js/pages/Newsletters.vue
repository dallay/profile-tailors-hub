<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Form, Link, router, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
import { newsletterTabFromUrl, type NewsletterTab } from '@/lib/application-navigation';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
type Subscriber = {
    id: number;
    email: string;
    status: string;
    consent_source: string;
    consented_at: number;
    referral_code: string;
    referral_count: number;
};
type Campaign = {
    id: number;
    subject: string;
    body: string;
    revision: number;
    state: string;
    sent: number;
    pending: number;
    uncertain: number;
    suppressed: number;
    failed: number;
    updated_at: number;
};
type AnalyticsSummary = {
    subscribers: number;
    activeSubscribers: number;
    sent: number;
    pending: number;
    uncertain: number;
    failed: number;
    suppressed: number;
};
type DeliverabilitySummary = { bounced: number; complained: number };
type Publication = {
    id: number;
    name: string;
    description: string;
    accentColor: string;
    publicEnabled: boolean;
};
type Template = { id: number; name: string; subject: string; body: string; updatedAt: number };
type Recommendation = {
    id: number;
    name: string;
    url: string;
    description: string;
    enabled: boolean;
};
type ResendAccount = {
    configured: boolean;
    keyLastFour: string | null;
    domainCount: number;
    hasSenderOverride: boolean;
};
type DomainRecord = {
    record: string;
    name: string;
    recordType: string;
    value: string;
    status: string;
    ttl: string | number | null;
    priority: number | null;
};
type NewsletterDomain = {
    id: number;
    name: string;
    region: string;
    status: string;
    records: DomainRecord[];
    inUse: boolean;
};
type NewsletterSender = {
    fromName: string;
    fromEmail: string;
    domainId: number;
    domainName: string;
    domainStatus: string;
};
type Segment = {
    id: number;
    name: string;
    status: string | null;
    consentSource: string | null;
    subscriberCount: number;
};
type Sequence = {
    id: number;
    name: string;
    trigger: string;
    status: 'draft' | 'active' | 'paused';
    stepCount: number;
    runCount: number;
};
type SequenceStep = {
    id: number;
    sequenceId: number;
    position: number;
    kind: 'email' | 'wait';
    templateId: number | null;
    templateName: string | null;
    delayDays: number;
};
type SequenceRun = {
    id: number;
    sequenceId: number;
    sequenceName: string;
    subscriberEmail: string;
    status: string;
    currentStep: number;
    startedAt: number;
    finishedAt: number | null;
};
type SequenceStepForm = { kind: 'email' | 'wait'; template_id: string; delay_days: string };
type Paginated<T> = {
    data: T[];
    current_page: number;
    previous_page_url: string | null;
    next_page_url: string | null;
};
const props = defineProps<{
    activeWorkspace: { id: number; name: string; role: string };
    publications: Publication[];
    activePublication: Publication;
    activeSegment: Segment | null;
    templates: Template[];
    segments: Segment[];
    recommendations: Recommendation[];
    resendAccount: ResendAccount;
    domains: NewsletterDomain[];
    sender: NewsletterSender | null;
    analytics: AnalyticsSummary;
    deliverability: DeliverabilitySummary;
    activeSegmentId: number | null;
    sequences: Sequence[];
    activeSequence: Sequence | null;
    activeSequenceId: number | null;
    sequenceSteps: SequenceStep[];
    sequenceRuns: SequenceRun[];
    mailDriver: string;
    csrfToken: string;
    subscribers: Paginated<Subscriber> | null;
    campaigns: Paginated<Campaign>;
}>();
const path = '/w/' + props.activeWorkspace.id + '/newsletters';
// Sending to the subscriber list and recording an unsubscribe are owner actions.
const isOwner = computed(() => props.activeWorkspace.role === 'owner');
const options = { headers: { 'X-CSRF-TOKEN': props.csrfToken }, preserveScroll: true };
const page = usePage();
const tab = ref(newsletterTabFromUrl(page.url));
const pageTitles: Record<NewsletterTab, [string, string]> = {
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
const verifiedDomains = computed(() => props.domains.filter((domain) => domain.status === 'verified'));
const canRotateResendKey = computed(
    () => props.resendAccount.domainCount === 0 && !props.resendAccount.hasSenderOverride,
);
const appearanceName = ref(props.activePublication.name);
const appearanceDescription = ref(props.activePublication.description);
const appearanceAccentColor = ref(props.activePublication.accentColor);
const appearancePublicEnabled = ref(props.activePublication.publicEnabled);
const appearanceSaved = ref(false);
const createPublicationOpen = ref(false);
const resendKeySaved = ref(false);
const senderSaved = ref(false);
const useGlobalSender = ref(props.sender === null);
const senderName = ref(props.sender?.fromName ?? '');
const senderEmail = ref(props.sender?.fromEmail ?? '');
const senderDomainId = ref(String(props.sender?.domainId ?? ''));
const domainDialog = ref(false);
const domainName = ref('');
const domainRegion = ref('us-east-1');
watch(
    () => page.url,
    (url) => {
        tab.value = newsletterTabFromUrl(url);
    },
);
watch(
    () => props.activePublication,
    (publication) => {
        appearanceName.value = publication.name;
        appearanceDescription.value = publication.description;
        appearanceAccentColor.value = publication.accentColor;
        appearancePublicEnabled.value = publication.publicEnabled;
        appearanceSaved.value = false;
        useGlobalSender.value = props.sender === null;
        senderName.value = props.sender?.fromName ?? '';
        senderEmail.value = props.sender?.fromEmail ?? '';
        senderDomainId.value = String(props.sender?.domainId ?? '');
        senderSaved.value = false;
    },
);
watch(
    () => props.sender,
    (sender) => {
        useGlobalSender.value = sender === null;
        senderName.value = sender?.fromName ?? '';
        senderEmail.value = sender?.fromEmail ?? '';
        senderDomainId.value = String(sender?.domainId ?? '');
        senderSaved.value = false;
    },
);
const campaignForm = useForm({ subject: '', body: '', revision: undefined as number | undefined });
const subscriberForm = useForm({ email: '', consent_source: '', confirmed: false });
const sendForm = useForm({ revision: 0 });
const actionForm = useForm({});
const editing = ref<Campaign>();
const templateDialog = ref(false);
const segmentDialog = ref(false);
const recommendationDialog = ref(false);
const sequenceDialog = ref(false);
const templateBody = ref('');
const segmentStatus = ref('subscribed');
const segmentConsentSource = ref('');
const sequenceName = ref('');
const sequenceStepsForm = ref<SequenceStepForm[]>([]);
const campaignBodyError = computed(() =>
    isCampaignBodyWithinByteLimit(campaignForm.body)
        ? undefined
        : t('Content must be 100,000 UTF-8 bytes or less.', 'El contenido no puede superar 100.000 bytes UTF-8.'),
);
const templateBodyError = computed(() =>
    templateBody.value && !isCampaignBodyWithinByteLimit(templateBody.value)
        ? t('Content must be 100,000 UTF-8 bytes or less.', 'El contenido no puede superar 100.000 bytes UTF-8.')
        : undefined,
);
const busy = computed(
    () => campaignForm.processing || subscriberForm.processing || sendForm.processing || actionForm.processing,
);
function setTab(next: NewsletterTab) {
    if (busy.value || tab.value === next) return;
    router.get(
        path,
        {
            publicationId: String(props.activePublication.id),
            ...(next === 'subscribers' && props.activeSegmentId ? { segmentId: String(props.activeSegmentId) } : {}),
            subscribers_page: String(props.subscribers?.current_page ?? 1),
            campaigns_page: String(props.campaigns.current_page),
            tab: next,
        },
        { preserveState: true, preserveScroll: true },
    );
}

function switchPublication(event: Event) {
    if (busy.value || !(event.currentTarget instanceof HTMLSelectElement)) return;
    const publicationId = Number(event.currentTarget.value);
    if (
        busy.value ||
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

const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    if (!flash) return undefined;
    const messages = {
        campaign_queued: t('Campaign queued.', 'Campaña puesta en cola.'),
        campaign_saved: t('Draft saved.', 'Borrador guardado.'),
        subscriber_added: t('Subscriber added.', 'Suscriptor añadido.'),
        subscriber_unsubscribed: t('Subscriber unsubscribed.', 'Suscriptor dado de baja.'),
        template_saved: t('Template saved.', 'Plantilla guardada.'),
        template_deleted: t('Template deleted.', 'Plantilla eliminada.'),
        segment_saved: t('Segment saved.', 'Segmento guardado.'),
        segment_deleted: t('Segment deleted.', 'Segmento eliminado.'),
        recommendation_saved: t('Recommendation saved.', 'Recomendación guardada.'),
        recommendation_deleted: t('Recommendation removed.', 'Recomendación eliminada.'),
        resend_key_saved: t('Resend key saved.', 'Clave de Resend guardada.'),
        resend_key_deleted: t('Resend key removed.', 'Clave de Resend eliminada.'),
        domain_saved: t('Domain added.', 'Dominio añadido.'),
        domain_verified: t('Verification requested.', 'Verificación solicitada.'),
        domain_refreshed: t('Domain status refreshed.', 'Estado del dominio actualizado.'),
        domain_deleted: t('Domain removed.', 'Dominio eliminado.'),
    };
    return messages[flash.code as keyof typeof messages];
});
const campaignHeading = computed(() =>
    editing.value
        ? t('Edit issue', 'Editar edición')
        : tab.value === 'drafts'
          ? t('New draft', 'Nuevo borrador')
          : t('New issue', 'Nueva edición'),
);
const campaignEmptyState = computed(() =>
    tab.value === 'drafts'
        ? t('No drafts yet.', 'Todavía no hay borradores.')
        : t('No issues yet.', 'Todavía no hay ediciones.'),
);
const publicFormUrl = computed(
    () => `/newsletters/subscribe/${props.activeWorkspace.id}?publicationId=${props.activePublication.id}`,
);
const publicArchiveUrl = computed(() => `/newsletters/publications/${props.activePublication.id}`);
const allSubscribersUrl = computed(() => `${path}?publicationId=${props.activePublication.id}&tab=subscribers`);

function referralUrl(subscriber: Subscriber) {
    return `${publicFormUrl.value}&ref=${encodeURIComponent(subscriber.referral_code)}`;
}
function newsletterError(errors: object) {
    return (errors as { newsletter?: string }).newsletter;
}
function clearAllNewsletterErrors() {
    campaignForm.clearErrors();
    subscriberForm.clearErrors();
    sendForm.clearErrors();
    actionForm.clearErrors();
}
const formError = computed(
    () =>
        newsletterError(campaignForm.errors) ||
        newsletterError(subscriberForm.errors) ||
        newsletterError(sendForm.errors) ||
        newsletterError(actionForm.errors),
);

function mutationUrl(url: string, nextTab: NewsletterTab = tab.value) {
    const state = new URLSearchParams({
        publicationId: String(props.activePublication.id),
        subscribers_page: String(props.subscribers?.current_page ?? 1),
        campaigns_page: String(props.campaigns.current_page),
        tab: nextTab,
    });
    if (nextTab === 'subscribers' && props.activeSegmentId) {
        state.set('segmentId', String(props.activeSegmentId));
    }
    return `${url}?${state.toString()}`;
}

function useTemplate(template: Template) {
    editing.value = undefined;
    campaignForm.subject = template.subject;
    campaignForm.body = template.body;
    campaignForm.revision = undefined;
    setTab('drafts');
}

function deleteTemplate(id: number) {
    actionForm.post(mutationUrl(path + '/templates/' + id + '/delete', 'templates'), {
        ...options,
        onSuccess: () => actionForm.reset(),
    });
}

function deleteSegment(id: number) {
    actionForm.post(mutationUrl(path + '/segments/' + id + '/delete', 'segments'), {
        ...options,
        onSuccess: () => actionForm.reset(),
    });
}

function deleteRecommendation(id: number) {
    actionForm.post(mutationUrl(path + '/recommendations/' + id + '/delete', 'recommendations'), {
        ...options,
        onSuccess: () => actionForm.reset(),
    });
}

function deleteResendKey() {
    actionForm.post(mutationUrl(path + '/providers/resend/delete', 'sending'), {
        ...options,
        onSuccess: () => actionForm.reset(),
    });
}

function domainAction(domain: NewsletterDomain, action: 'verify' | 'refresh' | 'delete') {
    actionForm.post(mutationUrl(path + `/domains/${domain.id}/${action}`, 'domains'), {
        ...options,
        onSuccess: () => actionForm.reset(),
    });
}

function domainStatusLabel(status: string) {
    if (status === 'verified') return t('Verified', 'Verificado');
    if (status === 'pending') return t('Pending verification', 'Verificación pendiente');
    return t('Needs attention: ', 'Requiere atención: ') + status.replaceAll('_', ' ');
}

function beginSequence() {
    sequenceName.value = '';
    sequenceStepsForm.value = props.templates.length
        ? [
              { kind: 'email', template_id: String(props.templates[0].id), delay_days: '0' },
              { kind: 'wait', template_id: '', delay_days: '3' },
          ]
        : [];
    sequenceDialog.value = true;
}

function addSequenceStep(kind: SequenceStepForm['kind']) {
    sequenceStepsForm.value.push({
        kind,
        template_id: kind === 'email' ? String(props.templates[0]?.id ?? '') : '',
        delay_days: kind === 'wait' ? '1' : '0',
    });
}

function removeSequenceStep(index: number) {
    sequenceStepsForm.value.splice(index, 1);
}

function sequenceUrl(sequence: Sequence) {
    return `${path}?publicationId=${props.activePublication.id}&tab=sequences&sequenceId=${sequence.id}`;
}

function updateSequenceStatus(sequence: Sequence, status: 'active' | 'paused') {
    router.post(mutationUrl(path + `/sequences/${sequence.id}/status`, 'workflows'), { status }, options);
}

function segmentHref(segment: Segment) {
    return `${path}?publicationId=${props.activePublication.id}&segmentId=${segment.id}&tab=subscribers`;
}

function segmentDescription(segment: Segment) {
    const status = segment.status
        ? segment.status === 'subscribed'
            ? t('Subscribed', 'Suscrito')
            : segment.status === 'pending'
              ? t('Pending', 'Pendiente')
              : t('Unsubscribed', 'Dado de baja')
        : t('Any status', 'Cualquier estado');
    const source = segment.consentSource || t('Any consent source', 'Cualquier fuente de consentimiento');
    return `${status} · ${source}`;
}

function sequenceStatusLabel(status: Sequence['status']) {
    const labels: Record<Sequence['status'], [string, string]> = {
        draft: ['Draft', 'Borrador'],
        active: ['Active', 'Activo'],
        paused: ['Paused', 'Pausado'],
    };
    return t(...labels[status]);
}

function edit(campaign?: Campaign) {
    if (busy.value) return;
    editing.value = campaign;
    campaignForm.subject = campaign?.subject ?? '';
    campaignForm.body = campaign?.body ?? '';
    campaignForm.revision = campaign?.revision;
    campaignForm.clearErrors();
}

function saveCampaign() {
    if (!isCampaignBodyWithinByteLimit(campaignForm.body)) return;
    campaignForm.post(
        mutationUrl(
            path + '/campaigns' + (editing.value ? '/' + editing.value.id : ''),
            editing.value ? tab.value : 'drafts',
        ),
        {
            ...options,
            onSuccess: () => {
                clearAllNewsletterErrors();
                editing.value = undefined;
                campaignForm.reset();
            },
        },
    );
}

function saveSubscriber() {
    subscriberForm.post(mutationUrl(path + '/subscribers', 'subscribers'), {
        ...options,
        onSuccess: () => {
            clearAllNewsletterErrors();
            subscriberForm.reset();
        },
    });
}

function unsubscribe(id: number) {
    actionForm.post(mutationUrl(path + '/subscribers/' + id + '/unsubscribe', 'subscribers'), {
        ...options,
        onSuccess: clearAllNewsletterErrors,
    });
}
function send(campaign: Campaign) {
    if (
        busy.value ||
        !window.confirm(
            t(
                'Send this campaign to all currently subscribed contacts?',
                '¿Enviar esta campaña a todos los contactos suscritos actualmente?',
            ),
        )
    )
        return;
    sendForm.revision = campaign.revision;
    sendForm.post(mutationUrl(path + '/campaigns/' + campaign.id + '/send', 'issues'), {
        ...options,
        onSuccess: () => {
            clearAllNewsletterErrors();
            editing.value = undefined;
            campaignForm.reset();
        },
    });
}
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
                        for="newsletter-publication"
                        :text="t('Publication', 'Publicación')"
                    />
                    <select
                        id="newsletter-publication"
                        aria-labelledby="newsletter-publication-label"
                        :value="String(activePublication.id)"
                        :disabled="busy"
                        @change="switchPublication"
                        class="border-input bg-background text-foreground focus-visible:border-ring focus-visible:ring-ring/50 h-8 min-w-52 rounded-lg border px-2.5 text-sm outline-none focus-visible:ring-3"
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
                <Button v-if="isOwner" type="button" :disabled="busy" @click="createPublicationOpen = true">{{
                    t('New publication', 'Nueva publicación')
                }}</Button>
            </div>
        </header>
        <Dialog v-model:open="createPublicationOpen">
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{{ t('New publication', 'Nueva publicación') }}</DialogTitle>
                    <DialogDescription>{{
                        t(
                            'Create a separate newsletter audience and issue space.',
                            'Crea un espacio separado para suscriptores y ediciones.',
                        )
                    }}</DialogDescription>
                </DialogHeader>
                <Form
                    :action="path + '/publications'"
                    method="post"
                    class="grid gap-4"
                    v-slot="{ errors, processing }"
                    @success="createPublicationOpen = false"
                >
                    <Field :data-invalid="errors.name ? 'true' : undefined">
                        <FieldLabel
                            id="publication-name-label"
                            for="publication-name"
                            :text="t('Publication name', 'Nombre de la publicación')"
                        />
                        <Input
                            id="publication-name"
                            aria-labelledby="publication-name-label"
                            name="name"
                            required
                            maxlength="120"
                            :aria-invalid="Boolean(errors.name)"
                            :disabled="processing"
                        />
                        <FieldError v-if="errors.name" :errors="[errors.name]" />
                    </Field>
                    <Button type="submit" :disabled="processing">{{
                        t('Create publication', 'Crear publicación')
                    }}</Button>
                </Form>
            </DialogContent>
        </Dialog>
        <p v-if="mailDriver === 'log'" class="rounded-lg border p-4 text-sm">
            {{
                t(
                    'The log mailer is active. Newsletter messages are blocked outside tests and are not delivered.',
                    'El mailer de registro está activo. Los mensajes de Newsletters se bloquean fuera de las pruebas y no se entregan.',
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
        <p v-if="formError" role="alert" class="text-sm text-destructive">{{ formError }}</p>
        <template v-if="tab === 'issues' || tab === 'drafts'">
            <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="saveCampaign">
                <h2 class="font-semibold">{{ campaignHeading }}</h2>
                <label class="grid gap-1 text-sm"
                    >{{ t('Subject', 'Asunto')
                    }}<input
                        v-model="campaignForm.subject"
                        required
                        maxlength="200"
                        :disabled="busy"
                        class="rounded-md border bg-background p-2"
                /></label>
                <p v-if="campaignForm.errors.subject" role="alert" class="text-sm text-destructive">
                    {{ campaignForm.errors.subject }}
                </p>
                <label class="grid gap-1 text-sm"
                    >{{ t('Content', 'Contenido')
                    }}<textarea
                        v-model="campaignForm.body"
                        required
                        rows="7"
                        :disabled="busy"
                        class="rounded-md border bg-background p-2"
                    />
                </label>
                <p v-if="campaignBodyError || campaignForm.errors.body" role="alert" class="text-sm text-destructive">
                    {{ campaignBodyError || campaignForm.errors.body }}
                </p>
                <div class="flex gap-2">
                    <Button type="submit" :disabled="busy || editing?.state === 'queued'">{{
                        t('Save draft', 'Guardar borrador')
                    }}</Button
                    ><Button
                        v-if="isOwner && editing && editing.state === 'draft'"
                        type="button"
                        variant="outline"
                        :disabled="
                            busy || campaignForm.subject !== editing.subject || campaignForm.body !== editing.body
                        "
                        @click="send(editing)"
                        >{{ t('Send issue', 'Enviar edición') }}</Button
                    ><Button v-if="editing" type="button" variant="outline" :disabled="busy" @click="edit()">{{
                        t('Cancel', 'Cancelar')
                    }}</Button>
                </div>
                <p
                    v-if="
                        editing &&
                        editing.state === 'draft' &&
                        (campaignForm.subject !== editing.subject || campaignForm.body !== editing.body)
                    "
                    class="text-sm text-muted-foreground"
                >
                    {{ t('Save your changes before sending.', 'Guarda los cambios antes de enviar.') }}
                </p>
            </form>
            <section class="max-w-2xl divide-y rounded-lg border">
                <p v-if="!campaigns.data.length" class="p-4 text-sm text-muted-foreground">
                    {{ campaignEmptyState }}
                </p>
                <button
                    v-for="campaign in campaigns.data"
                    :key="campaign.id"
                    class="block w-full p-4 text-left hover:bg-muted"
                    :disabled="busy"
                    @click="edit(campaign)"
                >
                    <span class="font-medium">{{ campaign.subject }}</span
                    ><span class="block text-sm text-muted-foreground"
                        >{{ campaign.state === 'queued' ? t('Queued', 'En cola') : t('Draft', 'Borrador')
                        }}<template v-if="campaign.state === 'queued'">
                            · {{ campaign.sent }} {{ t('accepted by mailer', 'aceptados por el transporte') }} ·
                            {{ campaign.pending }} {{ t('pending', 'pendientes') }} · {{ campaign.uncertain }}
                            {{ t('uncertain', 'inciertos') }} · {{ campaign.failed }} {{ t('failed', 'fallidos') }} ·
                            {{ campaign.suppressed }}
                            {{ t('suppressed', 'excluidos') }}</template
                        >
                        · {{ new Date(campaign.updated_at * 1000).toLocaleString() }}</span
                    >
                </button>
            </section>
            <nav
                v-if="campaigns.previous_page_url || campaigns.next_page_url"
                class="flex max-w-2xl justify-between"
                :aria-label="
                    tab === 'drafts'
                        ? t('Draft pages', 'Páginas de borradores')
                        : t('Issue pages', 'Páginas de ediciones')
                "
            >
                <Link
                    v-if="campaigns.previous_page_url"
                    :href="campaigns.previous_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{
                        tab === 'drafts'
                            ? t('Previous drafts', 'Borradores anteriores')
                            : t('Previous issues', 'Ediciones anteriores')
                    }}
                </Link>
                <span v-else />
                <Link
                    v-if="campaigns.next_page_url"
                    :href="campaigns.next_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{ tab === 'drafts' ? t('More drafts', 'Más borradores') : t('More issues', 'Más ediciones') }}
                </Link>
            </nav>
        </template>
        <template v-else-if="tab === 'templates'">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <h2 class="text-lg font-semibold">{{ t('Saved templates', 'Plantillas guardadas') }}</h2>
                <Button type="button" @click="templateDialog = true">{{ t('New template', 'Nueva plantilla') }}</Button>
            </header>
            <Empty v-if="!templates.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No templates yet', 'Todavía no hay plantillas') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Save reusable subject and body content for this publication.',
                            'Guarda asuntos y contenido reutilizables para esta publicación.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="template in templates" :key="template.id">
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle>{{ template.name }}</CardTitle>
                            <CardDescription>{{ template.subject }}</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <p class="line-clamp-4 whitespace-pre-wrap text-sm text-muted-foreground">
                                {{ template.body }}
                            </p>
                        </CardContent>
                        <CardFooter class="flex flex-wrap gap-2">
                            <Button type="button" size="sm" @click="useTemplate(template)">{{
                                t('Use template', 'Usar plantilla')
                            }}</Button>
                            <Button
                                v-if="isOwner"
                                type="button"
                                size="sm"
                                variant="outline"
                                :disabled="busy"
                                @click="deleteTemplate(template.id)"
                            >
                                {{ t('Delete', 'Eliminar') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="templateDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{{ t('New template', 'Nueva plantilla') }}</DialogTitle>
                        <DialogDescription>{{
                            t(
                                'Templates can be used to start a new issue.',
                                'Las plantillas permiten iniciar una edición nueva.',
                            )
                        }}</DialogDescription>
                    </DialogHeader>
                    <Form
                        :action="mutationUrl(path + '/templates', 'templates')"
                        method="post"
                        class="grid gap-4"
                        v-slot="{ errors, processing }"
                        @success="
                            templateDialog = false;
                            templateBody = '';
                        "
                    >
                        <Field :data-invalid="errors.name ? 'true' : undefined">
                            <FieldLabel
                                id="template-name-label"
                                for="template-name"
                                :text="t('Template name', 'Nombre de la plantilla')"
                            />
                            <Input
                                id="template-name"
                                aria-labelledby="template-name-label"
                                name="name"
                                required
                                maxlength="120"
                                :aria-invalid="Boolean(errors.name)"
                                :disabled="processing"
                            />
                            <FieldError v-if="errors.name" :errors="[errors.name]" />
                        </Field>
                        <Field :data-invalid="errors.subject ? 'true' : undefined">
                            <FieldLabel
                                id="template-subject-label"
                                for="template-subject"
                                :text="t('Subject', 'Asunto')"
                            />
                            <Input
                                id="template-subject"
                                aria-labelledby="template-subject-label"
                                name="subject"
                                required
                                maxlength="200"
                                :aria-invalid="Boolean(errors.subject)"
                                :disabled="processing"
                            />
                            <FieldError v-if="errors.subject" :errors="[errors.subject]" />
                        </Field>
                        <Field :data-invalid="Boolean(errors.body) || Boolean(templateBodyError) ? 'true' : undefined">
                            <FieldLabel
                                id="template-body-label"
                                for="template-body"
                                :text="t('Content', 'Contenido')"
                            />
                            <Textarea
                                id="template-body"
                                aria-labelledby="template-body-label"
                                v-model="templateBody"
                                name="body"
                                required
                                rows="7"
                                :aria-invalid="Boolean(errors.body) || Boolean(templateBodyError)"
                                :disabled="processing"
                            />
                            <FieldError
                                v-if="errors.body || templateBodyError"
                                :errors="[errors.body ?? templateBodyError]"
                            />
                        </Field>
                        <Button type="submit" :disabled="processing || Boolean(templateBodyError)">
                            {{ t('Save template', 'Guardar plantilla') }}
                        </Button>
                    </Form>
                </DialogContent>
            </Dialog>
        </template>
        <template v-else-if="tab === 'segments'">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold">{{ t('Saved segments', 'Segmentos guardados') }}</h2>
                    <p class="text-sm text-muted-foreground">
                        {{
                            t(
                                'Segments use subscriber status and consent source.',
                                'Los segmentos usan el estado del suscriptor y la fuente de consentimiento.',
                            )
                        }}
                    </p>
                </div>
                <Button v-if="isOwner" type="button" @click="segmentDialog = true">{{
                    t('New segment', 'Nuevo segmento')
                }}</Button>
            </header>
            <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'Only workspace owners can manage saved segments.',
                        'Solo los propietarios del espacio pueden administrar segmentos guardados.',
                    )
                }}
            </p>
            <Empty v-else-if="!segments.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No saved segments yet', 'Todavía no hay segmentos') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Save a status or consent-source filter for this publication.',
                            'Guarda un filtro de estado o fuente de consentimiento para esta publicación.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="segment in segments" :key="segment.id">
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle>{{ segment.name }}</CardTitle>
                            <CardDescription>{{ segmentDescription(segment) }}</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <p class="text-2xl font-semibold tabular-nums">{{ segment.subscriberCount }}</p>
                            <p class="text-sm text-muted-foreground">
                                {{ t('Matching subscribers', 'Suscriptores coincidentes') }}
                            </p>
                        </CardContent>
                        <CardFooter class="flex flex-wrap gap-2">
                            <Button as-child size="sm" variant="outline">
                                <Link :href="segmentHref(segment)">{{
                                    t('View subscribers', 'Ver suscriptores')
                                }}</Link>
                            </Button>
                            <Button
                                type="button"
                                size="sm"
                                variant="ghost"
                                :disabled="busy"
                                @click="deleteSegment(segment.id)"
                            >
                                {{ t('Delete', 'Eliminar') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="segmentDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{{ t('New segment', 'Nuevo segmento') }}</DialogTitle>
                        <DialogDescription>{{
                            t(
                                'Filter by the consent fields already recorded for subscribers.',
                                'Filtra con los datos de consentimiento ya registrados.',
                            )
                        }}</DialogDescription>
                    </DialogHeader>
                    <Form
                        :action="mutationUrl(path + '/segments', 'segments')"
                        method="post"
                        class="grid gap-4"
                        v-slot="{ errors, processing }"
                        @success="
                            segmentDialog = false;
                            segmentStatus = 'subscribed';
                            segmentConsentSource = '';
                        "
                    >
                        <Field :data-invalid="errors.name ? 'true' : undefined">
                            <FieldLabel
                                id="segment-name-label"
                                for="segment-name"
                                :text="t('Segment name', 'Nombre del segmento')"
                            />
                            <Input
                                id="segment-name"
                                aria-labelledby="segment-name-label"
                                name="name"
                                required
                                maxlength="120"
                                :aria-invalid="Boolean(errors.name)"
                                :disabled="processing"
                            />
                            <FieldError v-if="errors.name" :errors="[errors.name]" />
                        </Field>
                        <Field :data-invalid="errors.status ? 'true' : undefined">
                            <FieldLabel for="segment-status" :text="t('Subscriber status', 'Estado del suscriptor')" />
                            <NativeSelect
                                id="segment-status"
                                v-model="segmentStatus"
                                name="status"
                                :required="!segmentConsentSource.trim()"
                                :aria-invalid="Boolean(errors.status)"
                                :disabled="processing"
                            >
                                <option value="">{{ t('Any status', 'Cualquier estado') }}</option>
                                <option value="subscribed">{{ t('Subscribed', 'Suscrito') }}</option>
                                <option value="pending">
                                    {{ t('Pending confirmation', 'Pendiente de confirmación') }}
                                </option>
                                <option value="unsubscribed">{{ t('Unsubscribed', 'Dado de baja') }}</option>
                            </NativeSelect>
                            <FieldError v-if="errors.status" :errors="[errors.status]" />
                        </Field>
                        <Field :data-invalid="errors.consent_source ? 'true' : undefined">
                            <FieldLabel
                                id="segment-consent-source-label"
                                for="segment-consent-source"
                                :text="t('Consent source', 'Fuente de consentimiento')"
                            />
                            <Input
                                id="segment-consent-source"
                                aria-labelledby="segment-consent-source-label"
                                v-model="segmentConsentSource"
                                name="consent_source"
                                maxlength="500"
                                :aria-invalid="Boolean(errors.consent_source)"
                                :disabled="processing"
                            />
                            <FieldError v-if="errors.consent_source" :errors="[errors.consent_source]" />
                        </Field>
                        <Button type="submit" :disabled="processing">{{
                            t('Save segment', 'Guardar segmento')
                        }}</Button>
                    </Form>
                </DialogContent>
            </Dialog>
        </template>
        <template v-else-if="tab === 'subscribers'">
            <div v-if="activeSegment" class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-4">
                <p class="text-sm">
                    {{ t('Segment: ', 'Segmento: ') }}<span class="font-medium">{{ activeSegment.name }}</span> ·
                    {{ activeSegment.subscriberCount }}
                    {{ t('matching subscribers', 'suscriptores coincidentes') }}
                </p>
                <Button as-child variant="outline" size="sm">
                    <Link :href="allSubscribersUrl">{{ t('Clear segment', 'Quitar segmento') }}</Link>
                </Button>
            </div>
            <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="saveSubscriber">
                <h2 class="font-semibold">{{ t('Add subscriber', 'Añadir suscriptor') }}</h2>
                <label class="grid gap-1 text-sm"
                    >{{ t('Email', 'Correo electrónico')
                    }}<input
                        v-model="subscriberForm.email"
                        type="email"
                        required
                        maxlength="254"
                        :disabled="busy"
                        class="rounded-md border bg-background p-2"
                /></label>
                <p v-if="subscriberForm.errors.email" role="alert" class="text-sm text-destructive">
                    {{ subscriberForm.errors.email }}
                </p>
                <label class="grid gap-1 text-sm"
                    >{{ t('Consent evidence', 'Evidencia de consentimiento')
                    }}<input
                        v-model="subscriberForm.consent_source"
                        required
                        maxlength="500"
                        :disabled="busy"
                        class="rounded-md border bg-background p-2"
                        :placeholder="t('How and when was consent given?', '¿Cómo y cuándo dio su consentimiento?')"
                /></label>
                <p v-if="subscriberForm.errors.consent_source" role="alert" class="text-sm text-destructive">
                    {{ subscriberForm.errors.consent_source }}
                </p>
                <label class="flex items-start gap-2 text-sm"
                    ><input
                        v-model="subscriberForm.confirmed"
                        type="checkbox"
                        required
                        :disabled="busy"
                        class="mt-1"
                    />{{
                        t(
                            'I have permission to send this person newsletters.',
                            'Tengo permiso para enviar boletines a esta persona.',
                        )
                    }}</label
                >
                <p v-if="subscriberForm.errors.confirmed" role="alert" class="text-sm text-destructive">
                    {{ subscriberForm.errors.confirmed }}
                </p>
                <Button type="submit" :disabled="busy" class="w-fit">{{
                    t('Add subscriber', 'Añadir suscriptor')
                }}</Button>
            </form>
            <section v-if="isOwner && subscribers" class="max-w-2xl divide-y rounded-lg border">
                <p v-if="!subscribers.data.length" class="p-4 text-sm text-muted-foreground">
                    {{ t('No subscribers yet.', 'Todavía no hay suscriptores.') }}
                </p>
                <div
                    v-for="subscriber in subscribers.data"
                    :key="subscriber.id"
                    class="flex flex-wrap items-center justify-between gap-2 p-4"
                >
                    <div class="min-w-0">
                        <p class="break-all font-medium">{{ subscriber.email }}</p>
                        <p class="text-sm text-muted-foreground">
                            {{
                                subscriber.status === 'subscribed'
                                    ? t('Subscribed', 'Suscrito')
                                    : subscriber.status === 'pending'
                                      ? t('Awaiting confirmation', 'Pendiente de confirmación')
                                      : t('Unsubscribed', 'Dado de baja')
                            }}
                            · {{ subscriber.consent_source }}
                        </p>
                    </div>
                    <Button
                        v-if="isOwner && subscriber.status !== 'unsubscribed'"
                        size="sm"
                        variant="outline"
                        :disabled="busy"
                        @click="unsubscribe(subscriber.id)"
                        >{{ t('Record unsubscribe', 'Registrar baja') }}</Button
                    >
                </div>
            </section>
            <nav
                v-if="isOwner && subscribers && (subscribers.previous_page_url || subscribers.next_page_url)"
                class="flex max-w-2xl justify-between"
                :aria-label="t('Subscriber pages', 'Páginas de suscriptores')"
            >
                <Link
                    v-if="subscribers.previous_page_url"
                    :href="subscribers.previous_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{ t('Previous subscribers', 'Suscriptores anteriores') }}
                </Link>
                <span v-else />
                <Link
                    v-if="subscribers.next_page_url"
                    :href="subscribers.next_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{ t('More subscribers', 'Más suscriptores') }}
                </Link>
            </nav>
        </template>
        <template v-else-if="tab === 'forms'">
            <article class="max-w-2xl">
                <Card>
                    <CardHeader>
                        <CardTitle>{{ t('Public signup form', 'Formulario público de suscripción') }}</CardTitle>
                        <CardDescription>{{
                            t(
                                'This hosted form belongs to the active publication and requires consent and email confirmation.',
                                'Este formulario alojado pertenece a la publicación activa y requiere consentimiento y confirmación por correo.',
                            )
                        }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <p class="mb-3 break-all text-sm text-muted-foreground">{{ publicFormUrl }}</p>
                        <Button as-child variant="outline">
                            <Link :href="publicFormUrl" target="_blank" rel="noopener noreferrer">{{
                                t('Open public form', 'Abrir formulario público')
                            }}</Link>
                        </Button>
                    </CardContent>
                </Card>
            </article>
        </template>
        <template v-else-if="tab === 'pages'">
            <article class="max-w-2xl">
                <Card>
                    <CardHeader>
                        <CardTitle>{{ t('Public archive', 'Archivo público') }}</CardTitle>
                        <CardDescription>{{
                            t(
                                'Only Issues with sent deliveries appear in this publication archive.',
                                'El archivo solo muestra ediciones con entregas enviadas.',
                            )
                        }}</CardDescription>
                    </CardHeader>
                    <CardContent class="grid gap-3">
                        <Badge :variant="activePublication.publicEnabled ? 'secondary' : 'outline'">
                            {{
                                activePublication.publicEnabled
                                    ? t('Published', 'Publicado')
                                    : t('Disabled', 'Desactivado')
                            }}
                        </Badge>
                        <p class="break-all text-sm text-muted-foreground">{{ publicArchiveUrl }}</p>
                        <Button v-if="activePublication.publicEnabled" as-child variant="outline">
                            <Link :href="publicArchiveUrl" target="_blank" rel="noopener noreferrer">{{
                                t('Open public archive', 'Abrir archivo público')
                            }}</Link>
                        </Button>
                    </CardContent>
                </Card>
            </article>
        </template>
        <template v-else-if="tab === 'sending'">
            <header class="grid gap-1">
                <h2 class="text-lg font-semibold">{{ t('Sending settings', 'Ajustes de envío') }}</h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'A workspace Resend key uses BYOK; otherwise email uses the app mailer.',
                            'Una clave Resend del espacio usa BYOK; sin ella, el correo usa el proveedor global.',
                        )
                    }}
                </p>
            </header>
            <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ t('Resend workspace key', 'Clave Resend del espacio') }}</CardTitle>
                            <CardDescription>{{
                                t(
                                    'The key is encrypted at rest and never sent to the browser.',
                                    'La clave se cifra en el servidor y nunca se envía al navegador.',
                                )
                            }}</CardDescription>
                        </CardHeader>
                        <CardContent class="grid gap-4">
                            <p v-if="resendAccount.configured" class="text-sm">
                                {{ t('Resend key on file: ending in ', 'Clave Resend guardada: termina en ') }}
                                <span class="font-mono">{{ resendAccount.keyLastFour }}</span>
                            </p>
                            <p v-else class="text-sm text-muted-foreground">
                                {{ t('Not configured. The global ', 'Sin configurar. El proveedor global ')
                                }}<span class="font-medium">{{ mailDriver }}</span
                                >{{ t(' mailer will be used.', ' será el proveedor de envío.') }}
                            </p>
                            <p
                                v-if="resendAccount.domainCount || resendAccount.hasSenderOverride"
                                class="text-sm text-muted-foreground"
                            >
                                {{
                                    t(
                                        'Remove workspace domains and sender overrides before rotating or removing this key.',
                                        'Elimina los dominios y remitentes propios antes de cambiar o quitar esta clave.',
                                    )
                                }}
                            </p>
                            <Form
                                v-if="isOwner"
                                :action="mutationUrl(path + '/providers/resend', 'sending')"
                                method="post"
                                aria-labelledby="resend-key-title"
                                class="grid gap-3"
                                v-slot="{ errors, processing }"
                            >
                                <Field :data-invalid="errors.api_key ? 'true' : undefined">
                                    <FieldLabel
                                        id="resend-api-key-label"
                                        for="resend-api-key"
                                        :text="t('Resend API key', 'Clave API de Resend')"
                                    />
                                    <Input
                                        id="resend-api-key"
                                        aria-labelledby="resend-api-key-label"
                                        name="api_key"
                                        type="password"
                                        autocomplete="new-password"
                                        required
                                        maxlength="512"
                                        :disabled="processing || (resendAccount.configured && !canRotateResendKey)"
                                        :aria-invalid="Boolean(errors.api_key)"
                                    />
                                    <FieldError v-if="errors.api_key" :errors="[errors.api_key]" />
                                </Field>
                                <p v-if="errors.newsletter" role="alert" class="text-sm text-destructive">
                                    {{ errors.newsletter }}
                                </p>
                                <Button
                                    type="submit"
                                    :disabled="processing || (resendAccount.configured && !canRotateResendKey)"
                                >
                                    {{
                                        resendAccount.configured
                                            ? t('Replace Resend key', 'Reemplazar clave Resend')
                                            : t('Save Resend key', 'Guardar clave Resend')
                                    }}
                                </Button>
                            </Form>
                            <Button
                                v-if="isOwner && resendAccount.configured"
                                type="button"
                                variant="outline"
                                :disabled="busy || !canRotateResendKey"
                                @click="deleteResendKey"
                            >
                                {{ t('Remove Resend key', 'Quitar clave Resend') }}
                            </Button>
                        </CardContent>
                    </Card>
                </article>
                <article>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ t('Publication sender', 'Remitente de la publicación') }}</CardTitle>
                            <CardDescription>{{
                                t(
                                    'A custom From address must use a verified workspace domain.',
                                    'Un remitente propio debe usar un dominio verificado del espacio.',
                                )
                            }}</CardDescription>
                        </CardHeader>
                        <CardContent class="grid gap-4">
                            <p v-if="sender" class="text-sm">
                                {{ sender.fromName }} &lt;{{ sender.fromEmail }}&gt; · {{ sender.domainName }}
                            </p>
                            <p v-else class="text-sm text-muted-foreground">
                                {{
                                    t(
                                        'This publication uses the global From name and address.',
                                        'Esta publicación usa el nombre y dirección From globales.',
                                    )
                                }}
                            </p>
                            <Form
                                v-if="isOwner"
                                :action="mutationUrl(path + `/publications/${activePublication.id}/sender`, 'sending')"
                                method="post"
                                aria-labelledby="publication-sender-title"
                                class="grid gap-4"
                                v-slot="{ errors, processing }"
                                @success="senderSaved = true"
                            >
                                <input type="hidden" name="use_global" :value="useGlobalSender ? 'true' : 'false'" />
                                <Field orientation="horizontal">
                                    <Switch id="sender-use-global" v-model="useGlobalSender" :disabled="processing" />
                                    <FieldLabel
                                        for="sender-use-global"
                                        :text="t('Use global sender', 'Usar remitente global')"
                                    />
                                    <FieldDescription>{{
                                        t(
                                            'Uses MAIL_FROM_NAME and MAIL_FROM_ADDRESS.',
                                            'Usa MAIL_FROM_NAME y MAIL_FROM_ADDRESS.',
                                        )
                                    }}</FieldDescription>
                                </Field>
                                <template v-if="!useGlobalSender">
                                    <Field :data-invalid="errors.from_name ? 'true' : undefined">
                                        <FieldLabel
                                            id="sender-name-label"
                                            for="sender-name"
                                            :text="t('From name', 'Nombre del remitente')"
                                        />
                                        <Input
                                            id="sender-name"
                                            aria-labelledby="sender-name-label"
                                            v-model="senderName"
                                            name="from_name"
                                            required
                                            maxlength="120"
                                            :disabled="processing"
                                            :aria-invalid="Boolean(errors.from_name)"
                                        />
                                        <FieldError v-if="errors.from_name" :errors="[errors.from_name]" />
                                    </Field>
                                    <Field :data-invalid="errors.from_email ? 'true' : undefined">
                                        <FieldLabel
                                            id="sender-email-label"
                                            for="sender-email"
                                            :text="t('From email', 'Correo del remitente')"
                                        />
                                        <Input
                                            id="sender-email"
                                            aria-labelledby="sender-email-label"
                                            v-model="senderEmail"
                                            name="from_email"
                                            type="email"
                                            required
                                            maxlength="254"
                                            :disabled="processing"
                                            :aria-invalid="Boolean(errors.from_email)"
                                        />
                                        <FieldError v-if="errors.from_email" :errors="[errors.from_email]" />
                                    </Field>
                                    <Field :data-invalid="errors.domain_id ? 'true' : undefined">
                                        <FieldLabel
                                            id="sender-domain-label"
                                            for="sender-domain"
                                            :text="t('Verified domain', 'Dominio verificado')"
                                        />
                                        <select
                                            id="sender-domain"
                                            aria-labelledby="sender-domain-label"
                                            v-model="senderDomainId"
                                            name="domain_id"
                                            required
                                            :disabled="processing || !verifiedDomains.length"
                                            class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                                        >
                                            <option value="">
                                                {{ t('Select a verified domain', 'Selecciona un dominio verificado') }}
                                            </option>
                                            <option
                                                v-for="domain in verifiedDomains"
                                                :key="domain.id"
                                                :value="String(domain.id)"
                                            >
                                                {{ domain.name }}
                                            </option>
                                        </select>
                                        <FieldError v-if="errors.domain_id" :errors="[errors.domain_id]" />
                                    </Field>
                                    <p v-if="!verifiedDomains.length" class="text-sm text-muted-foreground">
                                        {{
                                            t(
                                                'Verify a Resend domain before using a custom sender.',
                                                'Verifica un dominio Resend antes de usar un remitente propio.',
                                            )
                                        }}
                                    </p>
                                </template>
                                <p v-if="errors.newsletter" role="alert" class="text-sm text-destructive">
                                    {{ errors.newsletter }}
                                </p>
                                <Button
                                    type="submit"
                                    :disabled="processing || (!useGlobalSender && !verifiedDomains.length)"
                                    >{{ t('Save sender', 'Guardar remitente') }}</Button
                                >
                                <output v-if="senderSaved" class="text-sm text-muted-foreground">{{
                                    t('Sender settings saved.', 'Remitente guardado.')
                                }}</output>
                            </Form>
                        </CardContent>
                    </Card>
                </article>
            </div>
        </template>
        <template v-else-if="tab === 'domains'">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold">{{ t('Sending domains', 'Dominios de envío') }}</h2>
                    <p class="text-sm text-muted-foreground">
                        {{
                            t(
                                'Domains are shared by publications in this workspace only.',
                                'Los dominios se comparten solo entre publicaciones de este espacio.',
                            )
                        }}
                    </p>
                </div>
                <Button v-if="isOwner && resendAccount.configured" type="button" @click="domainDialog = true">{{
                    t('Add domain', 'Añadir dominio')
                }}</Button>
            </header>
            <p v-if="!resendAccount.configured" class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'Configure a workspace Resend key before adding or verifying domains.',
                        'Configura una clave Resend del espacio antes de añadir o verificar dominios.',
                    )
                }}
            </p>
            <Empty v-else-if="!domains.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No sending domains yet', 'Todavía no hay dominios de envío') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Add a domain to publish DNS records and verify it through Resend.',
                            'Añade un dominio para obtener registros DNS y verificarlo con Resend.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="domain in domains" :key="domain.id">
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ domain.name }}</CardTitle>
                            <CardDescription>{{ domain.region }}</CardDescription>
                        </CardHeader>
                        <CardContent class="grid gap-3">
                            <Badge :variant="domain.status === 'verified' ? 'secondary' : 'outline'">{{
                                domainStatusLabel(domain.status)
                            }}</Badge>
                            <ul v-if="domain.records.length" class="grid gap-2">
                                <li
                                    v-for="record in domain.records"
                                    :key="`${record.recordType}-${record.name}-${record.value}`"
                                    class="grid gap-1 rounded-md border p-3 text-sm"
                                >
                                    <span class="font-medium"
                                        >{{ record.record }} · {{ record.recordType }} · {{ record.name }}</span
                                    >
                                    <code class="break-all">{{ record.value }}</code>
                                    <span class="text-muted-foreground"
                                        >{{ record.status }} · {{ t('TTL', 'TTL') }} {{ record.ttl ?? 'Auto' }}</span
                                    >
                                </li>
                            </ul>
                            <p v-else class="text-sm text-muted-foreground">
                                {{
                                    t('No DNS records were returned yet.', 'Resend todavía no devolvió registros DNS.')
                                }}
                            </p>
                            <p v-if="domain.inUse" class="text-sm text-muted-foreground">
                                {{ t('Used by a publication sender.', 'Usado por el remitente de una publicación.') }}
                            </p>
                        </CardContent>
                        <CardFooter class="flex flex-wrap gap-2">
                            <Button
                                v-if="isOwner && domain.status !== 'verified'"
                                type="button"
                                size="sm"
                                :disabled="busy"
                                @click="domainAction(domain, 'verify')"
                                >{{ t('Verify domain', 'Verificar dominio') }}</Button
                            >
                            <Button
                                v-if="isOwner"
                                type="button"
                                size="sm"
                                variant="outline"
                                :disabled="busy"
                                @click="domainAction(domain, 'refresh')"
                                >{{ t('Refresh status', 'Actualizar estado') }}</Button
                            >
                            <Button
                                v-if="isOwner"
                                type="button"
                                size="sm"
                                variant="ghost"
                                :disabled="busy || domain.inUse"
                                @click="domainAction(domain, 'delete')"
                                >{{ t('Delete domain', 'Eliminar dominio') }}</Button
                            >
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="domainDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle id="newsletter-domain-title">{{
                            t('Add sending domain', 'Añadir dominio de envío')
                        }}</DialogTitle>
                        <DialogDescription>{{
                            t(
                                'Resend will return the DNS records required for verification.',
                                'Resend devolverá los registros DNS requeridos para verificarlo.',
                            )
                        }}</DialogDescription>
                    </DialogHeader>
                    <Form
                        :action="mutationUrl(path + '/domains', 'domains')"
                        method="post"
                        aria-labelledby="newsletter-domain-title"
                        class="grid gap-4"
                        v-slot="{ errors, processing }"
                        @success="
                            domainDialog = false;
                            domainName = '';
                        "
                    >
                        <Field :data-invalid="errors.name ? 'true' : undefined">
                            <FieldLabel
                                id="newsletter-domain-name-label"
                                for="newsletter-domain-name"
                                :text="t('Domain name', 'Nombre del dominio')"
                            />
                            <Input
                                id="newsletter-domain-name"
                                aria-labelledby="newsletter-domain-name-label"
                                v-model="domainName"
                                name="name"
                                required
                                maxlength="253"
                                :disabled="processing"
                                :aria-invalid="Boolean(errors.name)"
                            />
                            <FieldError v-if="errors.name" :errors="[errors.name]" />
                        </Field>
                        <Field :data-invalid="errors.region ? 'true' : undefined">
                            <FieldLabel
                                id="newsletter-domain-region-label"
                                for="newsletter-domain-region"
                                :text="t('Sending region', 'Región de envío')"
                            />
                            <select
                                id="newsletter-domain-region"
                                aria-labelledby="newsletter-domain-region-label"
                                v-model="domainRegion"
                                name="region"
                                required
                                :disabled="processing"
                                class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                            >
                                <option value="us-east-1">US East</option>
                                <option value="eu-west-1">EU West</option>
                                <option value="sa-east-1">South America East</option>
                                <option value="ap-northeast-1">Asia Pacific Northeast</option>
                            </select>
                            <FieldError v-if="errors.region" :errors="[errors.region]" />
                        </Field>
                        <p v-if="errors.newsletter" role="alert" class="text-sm text-destructive">
                            {{ errors.newsletter }}
                        </p>
                        <Button type="submit" :disabled="processing">{{ t('Add domain', 'Añadir dominio') }}</Button>
                    </Form>
                </DialogContent>
            </Dialog>
        </template>
        <template v-else-if="tab === 'analytics'">
            <header class="grid gap-1">
                <h2 class="text-lg font-semibold">
                    {{ t('Publication analytics', 'Analítica de la publicación') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Counts come from recorded subscribers and delivery states.',
                            'Los conteos usan suscriptores y estados de entrega registrados.',
                        )
                    }}
                </p>
            </header>
            <Empty v-if="analytics.subscribers === 0 && analytics.sent === 0 && analytics.pending === 0">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No analytics yet', 'Todavía no hay analítica') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Subscriber and delivery results will appear when this publication has activity.',
                            'Los resultados aparecerán cuando esta publicación tenga actividad.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-3">
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Subscribers', 'Suscriptores') }}</CardTitle></CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.subscribers }}
                            </p></CardContent
                        >
                    </Card>
                </article>
                <article>
                    <Card
                        ><CardHeader
                            ><CardTitle>{{ t('Active subscribers', 'Suscriptores activos') }}</CardTitle></CardHeader
                        >
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.activeSubscribers }}
                            </p></CardContent
                        >
                    </Card>
                </article>
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Sent deliveries', 'Entregas enviadas') }}</CardTitle></CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">{{ analytics.sent }}</p></CardContent
                        >
                    </Card>
                </article>
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Pending', 'Pendientes') }}</CardTitle></CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.pending }}
                            </p></CardContent
                        >
                    </Card>
                </article>
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Uncertain', 'Inciertas') }}</CardTitle></CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.uncertain }}
                            </p></CardContent
                        >
                    </Card>
                </article>
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Failed', 'Fallidas') }}</CardTitle></CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.failed }}
                            </p></CardContent
                        >
                    </Card>
                </article>
            </div>
        </template>
        <template v-else-if="tab === 'deliverability'">
            <header class="grid gap-1">
                <h2 class="text-lg font-semibold">{{ t('Deliverability', 'Entregabilidad') }}</h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Only provider outcomes and suppression states are shown.',
                            'Solo se muestran resultados del proveedor y estados de supresión.',
                        )
                    }}
                </p>
            </header>
            <Empty v-if="analytics.sent === 0 && deliverability.bounced === 0 && deliverability.complained === 0">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No delivery outcomes yet', 'Todavía no hay resultados de entrega') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Results will appear after email deliveries are recorded.',
                            'Los resultados aparecerán cuando se registren entregas de correo.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-3">
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Bounced', 'Rebotados') }}</CardTitle></CardHeader
                        ><CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ deliverability.bounced }}
                            </p></CardContent
                        ></Card
                    >
                </article>
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Complaints', 'Quejas') }}</CardTitle></CardHeader
                        ><CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ deliverability.complained }}
                            </p></CardContent
                        ></Card
                    >
                </article>
                <article>
                    <Card
                        ><CardHeader><CardTitle>{{ t('Suppressed', 'Suprimidos') }}</CardTitle></CardHeader
                        ><CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.suppressed }}
                            </p></CardContent
                        ></Card
                    >
                </article>
            </div>
            <p class="text-sm text-muted-foreground">
                {{
                    t(
                        'Open and click metrics are not available in the current provider data.',
                        'No hay métricas de aperturas y clics en los datos actuales del proveedor.',
                    )
                }}
            </p>
        </template>
        <template v-else-if="tab === 'appearance'">
            <article class="max-w-2xl">
                <Card>
                    <CardHeader>
                        <CardTitle as="h2" id="publication-appearance-title">{{
                            t('Publication appearance', 'Apariencia de la publicación')
                        }}</CardTitle>
                        <CardDescription>{{
                            t(
                                'These details appear at the top of the public archive.',
                                'Estos datos aparecen al inicio del archivo público.',
                            )
                        }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form
                            :action="
                                mutationUrl(path + `/publications/${activePublication.id}/appearance`, 'appearance')
                            "
                            method="post"
                            aria-labelledby="publication-appearance-title"
                            class="grid gap-4"
                            v-slot="{ errors, processing }"
                            @start="appearanceSaved = false"
                            @success="appearanceSaved = true"
                        >
                            <input
                                type="hidden"
                                name="public_enabled"
                                :value="appearancePublicEnabled ? 'true' : 'false'"
                            />
                            <Field :data-invalid="errors.name ? 'true' : undefined">
                                <FieldLabel
                                    id="appearance-name-label"
                                    for="appearance-name"
                                    :text="t('Publication name', 'Nombre de la publicación')"
                                />
                                <Input
                                    id="appearance-name"
                                    aria-labelledby="appearance-name-label"
                                    v-model="appearanceName"
                                    name="name"
                                    required
                                    maxlength="120"
                                    :disabled="processing || !isOwner"
                                    :aria-invalid="Boolean(errors.name)"
                                />
                                <FieldError v-if="errors.name" :errors="[errors.name]" />
                            </Field>
                            <Field :data-invalid="errors.description ? 'true' : undefined">
                                <FieldLabel
                                    id="appearance-description-label"
                                    for="appearance-description"
                                    :text="t('Description', 'Descripción')"
                                />
                                <Textarea
                                    id="appearance-description"
                                    aria-labelledby="appearance-description-label"
                                    v-model="appearanceDescription"
                                    name="description"
                                    rows="3"
                                    maxlength="500"
                                    :disabled="processing || !isOwner"
                                    :aria-invalid="Boolean(errors.description)"
                                />
                                <FieldError v-if="errors.description" :errors="[errors.description]" />
                            </Field>
                            <Field :data-invalid="errors.accent_color ? 'true' : undefined">
                                <div class="grid gap-3 sm:grid-cols-2">
                                    <Field>
                                        <FieldLabel
                                            id="appearance-accent-picker-label"
                                            for="appearance-accent-picker"
                                            :text="t('Accent color picker', 'Selector de color de acento')"
                                        />
                                        <Input
                                            id="appearance-accent-picker"
                                            aria-labelledby="appearance-accent-picker-label"
                                            v-model="appearanceAccentColor"
                                            type="color"
                                            class="h-12 w-16 p-1"
                                            :disabled="processing || !isOwner"
                                            :aria-describedby="
                                                errors.accent_color
                                                    ? 'appearance-accent-error'
                                                    : 'appearance-accent-help'
                                            "
                                        />
                                    </Field>
                                    <Field>
                                        <FieldLabel
                                            id="appearance-accent-color-label"
                                            for="appearance-accent-color"
                                            :text="t('Accent color hex', 'Color de acento hexadecimal')"
                                        />
                                        <Input
                                            id="appearance-accent-color"
                                            aria-labelledby="appearance-accent-color-label"
                                            v-model="appearanceAccentColor"
                                            name="accent_color"
                                            type="text"
                                            required
                                            pattern="^#[0-9A-Fa-f]{6}$"
                                            maxlength="7"
                                            :disabled="processing || !isOwner"
                                            :aria-invalid="Boolean(errors.accent_color)"
                                            :aria-describedby="
                                                errors.accent_color
                                                    ? 'appearance-accent-error'
                                                    : 'appearance-accent-help'
                                            "
                                        />
                                    </Field>
                                </div>
                                <FieldDescription id="appearance-accent-help">{{
                                    t(
                                        'Use a six-digit hex value. The accent is decorative; text keeps accessible theme colors.',
                                        'Usa un valor hexadecimal de seis dígitos. El acento es decorativo; el texto conserva los colores accesibles del tema.',
                                    )
                                }}</FieldDescription>
                                <FieldError
                                    v-if="errors.accent_color"
                                    id="appearance-accent-error"
                                    :errors="[errors.accent_color]"
                                />
                            </Field>
                            <Field orientation="horizontal">
                                <Switch
                                    id="appearance-public-enabled"
                                    v-model="appearancePublicEnabled"
                                    :disabled="processing || !isOwner"
                                    aria-describedby="appearance-public-help"
                                />
                                <FieldLabel
                                    for="appearance-public-enabled"
                                    :text="t('Publish archive', 'Publicar archivo')"
                                />
                                <FieldDescription id="appearance-public-help">{{
                                    t(
                                        'Disabled archives return not found.',
                                        'Los archivos desactivados devuelven no encontrado.',
                                    )
                                }}</FieldDescription>
                            </Field>
                            <Button v-if="isOwner" type="submit" :disabled="processing">{{
                                t('Save appearance', 'Guardar apariencia')
                            }}</Button>
                            <output v-if="appearanceSaved" class="text-sm text-muted-foreground">{{
                                t('Appearance saved.', 'Apariencia guardada.')
                            }}</output>
                        </Form>
                    </CardContent>
                </Card>
            </article>
        </template>
        <template v-else-if="tab === 'recommendations'">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold">
                        {{ t('Recommended newsletters', 'Boletines recomendados') }}
                    </h2>
                    <p class="text-sm text-muted-foreground">
                        {{
                            t(
                                'Add HTTPS links that appear on this publication’s archive.',
                                'Añade enlaces HTTPS que aparecerán en el archivo de esta publicación.',
                            )
                        }}
                    </p>
                </div>
                <Button v-if="isOwner" type="button" @click="recommendationDialog = true">{{
                    t('Add recommendation', 'Añadir recomendación')
                }}</Button>
            </header>
            <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'Only workspace owners can manage recommendations.',
                        'Solo los propietarios del espacio pueden gestionar recomendaciones.',
                    )
                }}
            </p>
            <Empty v-else-if="!recommendations.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No recommendations yet', 'Todavía no hay recomendaciones') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Add an HTTPS newsletter link for your readers.',
                            'Añade un enlace HTTPS a un boletín para tus lectores.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="recommendation in recommendations" :key="recommendation.id">
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle>{{ recommendation.name }}</CardTitle>
                            <CardDescription>{{ recommendation.description }}</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <a
                                :href="recommendation.url"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="break-all text-primary underline"
                            >
                                {{ recommendation.url }}
                            </a>
                        </CardContent>
                        <CardFooter v-if="isOwner">
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                :disabled="busy"
                                @click="deleteRecommendation(recommendation.id)"
                            >
                                {{ t('Remove recommendation', 'Quitar recomendación') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="recommendationDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle id="recommendation-dialog-title">{{
                            t('Add recommendation', 'Añadir recomendación')
                        }}</DialogTitle>
                        <DialogDescription>{{
                            t('Only HTTPS newsletter links are accepted.', 'Solo se aceptan enlaces HTTPS a boletines.')
                        }}</DialogDescription>
                    </DialogHeader>
                    <Form
                        :action="mutationUrl(path + '/recommendations', 'recommendations')"
                        method="post"
                        aria-labelledby="recommendation-dialog-title"
                        class="grid gap-4"
                        v-slot="{ errors, processing }"
                        @success="recommendationDialog = false"
                    >
                        <Field :data-invalid="errors.name ? 'true' : undefined">
                            <FieldLabel
                                id="recommendation-name-label"
                                for="recommendation-name"
                                :text="t('Newsletter name', 'Nombre del boletín')"
                            />
                            <Input
                                id="recommendation-name"
                                aria-labelledby="recommendation-name-label"
                                name="name"
                                required
                                maxlength="120"
                                :disabled="processing"
                                :aria-invalid="Boolean(errors.name)"
                            />
                            <FieldError v-if="errors.name" :errors="[errors.name]" />
                        </Field>
                        <Field :data-invalid="errors.url ? 'true' : undefined">
                            <FieldLabel
                                id="recommendation-url-label"
                                for="recommendation-url"
                                :text="t('HTTPS URL', 'URL HTTPS')"
                            />
                            <Input
                                id="recommendation-url"
                                aria-labelledby="recommendation-url-label"
                                name="url"
                                type="url"
                                pattern="https://.*"
                                required
                                maxlength="2048"
                                :disabled="processing"
                                :aria-invalid="Boolean(errors.url)"
                            />
                            <FieldError v-if="errors.url" :errors="[errors.url]" />
                        </Field>
                        <Field :data-invalid="errors.description ? 'true' : undefined">
                            <FieldLabel
                                id="recommendation-description-label"
                                for="recommendation-description"
                                :text="t('Description', 'Descripción')"
                            />
                            <Textarea
                                id="recommendation-description"
                                aria-labelledby="recommendation-description-label"
                                name="description"
                                rows="3"
                                maxlength="500"
                                :disabled="processing"
                                :aria-invalid="Boolean(errors.description)"
                            />
                            <FieldError v-if="errors.description" :errors="[errors.description]" />
                        </Field>
                        <p v-if="errors.newsletter" role="alert" class="text-sm text-destructive">
                            {{ errors.newsletter }}
                        </p>
                        <Button type="submit" :disabled="processing">{{
                            t('Save recommendation', 'Guardar recomendación')
                        }}</Button>
                    </Form>
                </DialogContent>
            </Dialog>
        </template>
        <template v-else-if="tab === 'referrals'">
            <header class="grid gap-1">
                <h2 class="text-lg font-semibold">
                    {{ t('Subscriber referrals', 'Referidos de suscriptores') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Only subscribers who confirm their address count as referrals. This version has no rewards.',
                            'Solo cuentan como referidos quienes confirman su dirección. Esta versión no ofrece premios.',
                        )
                    }}
                </p>
            </header>
            <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'Only workspace owners can view referral links.',
                        'Solo los propietarios del espacio pueden ver enlaces de referidos.',
                    )
                }}
            </p>
            <Empty v-else-if="!subscribers?.data.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No subscribers yet', 'Todavía no hay suscriptores') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Referral links appear after a subscriber joins this publication.',
                            'Los enlaces aparecen cuando alguien se suscribe a esta publicación.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-3">
                <article
                    v-for="subscriber in subscribers?.data ?? []"
                    :key="subscriber.id"
                    class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-4"
                >
                    <div class="min-w-0">
                        <p class="font-medium">{{ subscriber.email }}</p>
                        <p class="text-sm text-muted-foreground">
                            {{ subscriber.referral_count }}
                            {{ t('confirmed referrals', 'referidos confirmados') }} ·
                            <span class="font-mono">{{ subscriber.referral_code }}</span>
                        </p>
                    </div>
                    <Button as-child size="sm" variant="outline">
                        <Link :href="referralUrl(subscriber)" target="_blank" rel="noopener noreferrer">{{
                            t('Open referral form', 'Abrir formulario de referido')
                        }}</Link>
                    </Button>
                </article>
            </div>
            <nav
                v-if="subscribers"
                class="flex justify-between gap-3"
                :aria-label="t('Referral pages', 'Páginas de referidos')"
            >
                <Link
                    v-if="subscribers.previous_page_url"
                    :href="subscribers.previous_page_url"
                    preserve-state
                    class="text-primary underline"
                    >{{ t('Previous', 'Anterior') }}</Link
                >
                <Link
                    v-if="subscribers.next_page_url"
                    :href="subscribers.next_page_url"
                    preserve-state
                    class="ml-auto text-primary underline"
                    >{{ t('More', 'Más') }}</Link
                >
            </nav>
        </template>
        <template v-else-if="tab === 'workflows'">
            <header class="grid gap-1">
                <h2 class="text-lg font-semibold">
                    {{ t('Subscriber-confirmed workflows', 'Flujos al confirmar suscripción') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Only active workflows start for newly confirmed subscribers.',
                            'Solo los flujos activos comienzan para nuevos suscriptores confirmados.',
                        )
                    }}
                </p>
            </header>
            <Empty v-if="!sequences.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No workflows yet', 'Todavía no hay flujos') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t('Create a Sequence and activate it to begin.', 'Crea una secuencia y actívala para comenzar.')
                    }}</EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button as-child variant="outline">
                        <Link :href="`${path}?publicationId=${activePublication.id}&tab=sequences`">{{
                            t('Open sequences', 'Abrir secuencias')
                        }}</Link>
                    </Button>
                </EmptyContent>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="sequence in sequences" :key="sequence.id">
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle>{{ sequence.name }}</CardTitle>
                            <CardDescription>{{
                                t('Trigger: subscriber confirmed', 'Activador: suscriptor confirmado')
                            }}</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center gap-2">
                            <Badge :variant="sequence.status === 'active' ? 'secondary' : 'outline'">{{
                                sequenceStatusLabel(sequence.status)
                            }}</Badge>
                            <span class="text-sm text-muted-foreground">
                                {{ sequence.stepCount }} {{ t('steps', 'pasos') }} · {{ sequence.runCount }}
                                {{ t('runs', 'ejecuciones') }}
                            </span>
                        </CardContent>
                        <CardFooter class="flex flex-wrap gap-2">
                            <Button
                                v-if="isOwner"
                                type="button"
                                size="sm"
                                :disabled="busy"
                                @click="
                                    updateSequenceStatus(sequence, sequence.status === 'active' ? 'paused' : 'active')
                                "
                            >
                                {{
                                    sequence.status === 'active'
                                        ? t('Pause workflow', 'Pausar flujo')
                                        : t('Activate workflow', 'Activar flujo')
                                }}
                            </Button>
                            <Button as-child type="button" size="sm" variant="outline">
                                <Link :href="sequenceUrl(sequence)">{{ t('View sequence', 'Ver secuencia') }}</Link>
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <div class="grid gap-3">
                <h2 class="text-lg font-semibold">
                    {{ t('Recent sequence runs', 'Ejecuciones recientes') }}
                </h2>
                <Empty v-if="!sequenceRuns.length">
                    <EmptyHeader>
                        <EmptyTitle>{{ t('No sequence runs yet', 'Todavía no hay ejecuciones') }}</EmptyTitle>
                        <EmptyDescription>{{
                            t(
                                'A run starts after a subscriber confirms while a workflow is active.',
                                'Una ejecución comienza cuando alguien confirma mientras un flujo está activo.',
                            )
                        }}</EmptyDescription>
                    </EmptyHeader>
                </Empty>
                <ul v-else class="grid gap-2">
                    <li
                        v-for="run in sequenceRuns"
                        :key="run.id"
                        class="flex flex-wrap items-center justify-between gap-2 rounded-lg border p-3"
                    >
                        <span class="font-medium">{{ run.sequenceName }} · {{ run.subscriberEmail }}</span>
                        <Badge variant="outline">{{ t(run.status, run.status) }}</Badge>
                    </li>
                </ul>
            </div>
        </template>
        <template v-else-if="tab === 'sequences'">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h2 class="text-lg font-semibold">{{ t('Sequences', 'Secuencias') }}</h2>
                    <p class="text-sm text-muted-foreground">
                        {{
                            t(
                                'Use Email and Wait steps; conditional branches are not available.',
                                'Usa pasos de Email y Espera; no hay ramas condicionales.',
                            )
                        }}
                    </p>
                </div>
                <Button v-if="isOwner && templates.length" type="button" @click="beginSequence">{{
                    t('New sequence', 'Nueva secuencia')
                }}</Button>
            </header>
            <p v-if="!templates.length" class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'Create a Template before building a Sequence.',
                        'Crea una plantilla antes de diseñar una secuencia.',
                    )
                }}
            </p>
            <Empty v-else-if="!sequences.length">
                <EmptyHeader>
                    <EmptyTitle>{{ t('No sequences yet', 'Todavía no hay secuencias') }}</EmptyTitle>
                    <EmptyDescription>{{
                        t(
                            'Create a welcome sequence for newly confirmed subscribers.',
                            'Crea una secuencia de bienvenida para nuevos suscriptores confirmados.',
                        )
                    }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="sequence in sequences" :key="sequence.id">
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle>{{ sequence.name }}</CardTitle>
                            <CardDescription
                                >{{ sequence.stepCount }}
                                {{ t('Email/Wait steps', 'pasos de Email/Espera') }}</CardDescription
                            >
                        </CardHeader>
                        <CardContent>
                            <Badge :variant="sequence.status === 'active' ? 'secondary' : 'outline'">{{
                                sequenceStatusLabel(sequence.status)
                            }}</Badge>
                        </CardContent>
                        <CardFooter class="flex flex-wrap gap-2">
                            <Button
                                v-if="isOwner"
                                type="button"
                                size="sm"
                                :disabled="busy"
                                @click="
                                    updateSequenceStatus(sequence, sequence.status === 'active' ? 'paused' : 'active')
                                "
                            >
                                {{ sequence.status === 'active' ? t('Pause', 'Pausar') : t('Activate', 'Activar') }}
                            </Button>
                            <Button as-child type="button" size="sm" variant="outline">
                                <Link :href="sequenceUrl(sequence)">{{ t('Edit steps', 'Ver pasos') }}</Link>
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Card v-if="activeSequence">
                <CardHeader>
                    <CardTitle as="h2">{{ activeSequence.name }}</CardTitle>
                    <CardDescription>{{ t('Email and Wait steps', 'Pasos de Email y Espera') }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <ol class="grid gap-2">
                        <li v-for="step in sequenceSteps" :key="step.id" class="rounded-md border p-3">
                            <span class="font-medium"
                                >{{ step.position }}.
                                {{ step.kind === 'email' ? t('Email', 'Email') : t('Wait', 'Esperar') }}</span
                            >
                            <span v-if="step.kind === 'email'" class="ml-2 text-sm text-muted-foreground">{{
                                step.templateName
                            }}</span>
                            <span v-else class="ml-2 text-sm text-muted-foreground"
                                >{{ step.delayDays }} {{ t('days', 'días') }}</span
                            >
                        </li>
                    </ol>
                </CardContent>
            </Card>
            <Dialog v-model:open="sequenceDialog">
                <DialogContent class="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
                    <DialogHeader>
                        <DialogTitle>{{ t('New sequence', 'Nueva secuencia') }}</DialogTitle>
                        <DialogDescription>{{
                            t(
                                'This sequence starts only after an Owner activates it.',
                                'Esta secuencia comienza solo después de que un propietario la active.',
                            )
                        }}</DialogDescription>
                    </DialogHeader>
                    <Form
                        :action="mutationUrl(path + '/sequences', 'sequences')"
                        method="post"
                        class="grid gap-4"
                        v-slot="{ errors, processing }"
                        @success="
                            sequenceDialog = false;
                            sequenceName = '';
                            sequenceStepsForm = [];
                        "
                    >
                        <Field :data-invalid="errors.name ? 'true' : undefined">
                            <FieldLabel
                                id="sequence-name-label"
                                for="sequence-name"
                                :text="t('Sequence name', 'Nombre de la secuencia')"
                            />
                            <Input
                                id="sequence-name"
                                aria-labelledby="sequence-name-label"
                                v-model="sequenceName"
                                name="name"
                                required
                                maxlength="120"
                                :aria-invalid="Boolean(errors.name)"
                                :disabled="processing"
                            />
                            <FieldError v-if="errors.name" :errors="[errors.name]" />
                        </Field>
                        <FieldSet v-for="(step, index) in sequenceStepsForm" :key="index" class="rounded-lg border p-4">
                            <FieldLegend variant="label">{{ t('Step ', 'Paso ') }}{{ index + 1 }}</FieldLegend>
                            <input type="hidden" :name="`steps[${index}][kind]`" :value="step.kind" />
                            <FieldGroup class="grid gap-3 sm:grid-cols-2">
                                <Field v-if="step.kind === 'email'">
                                    <FieldLabel
                                        :for="`sequence-template-${index}`"
                                        :text="t('Email template', 'Plantilla de correo')"
                                    />
                                    <NativeSelect
                                        :id="`sequence-template-${index}`"
                                        v-model="step.template_id"
                                        :name="`steps[${index}][template_id]`"
                                        required
                                        :disabled="processing"
                                    >
                                        <option value="">
                                            {{ t('Select a Template', 'Selecciona una plantilla') }}
                                        </option>
                                        <option
                                            v-for="template in templates"
                                            :key="template.id"
                                            :value="String(template.id)"
                                        >
                                            {{ template.name }}
                                        </option>
                                    </NativeSelect>
                                    <input type="hidden" :name="`steps[${index}][delay_days]`" value="0" />
                                </Field>
                                <Field v-else>
                                    <FieldLabel
                                        :for="`sequence-wait-${index}`"
                                        :text="t('Wait days', 'Días de espera')"
                                    />
                                    <Input
                                        :id="`sequence-wait-${index}`"
                                        v-model="step.delay_days"
                                        :name="`steps[${index}][delay_days]`"
                                        type="number"
                                        min="1"
                                        max="365"
                                        required
                                        :disabled="processing"
                                    />
                                </Field>
                            </FieldGroup>
                            <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                :disabled="processing || sequenceStepsForm.length <= 1"
                                @click="removeSequenceStep(index)"
                            >
                                {{ t('Remove step', 'Eliminar paso') }}
                            </Button>
                        </FieldSet>
                        <FieldError v-if="errors.steps" :errors="[errors.steps]" />
                        <div class="flex flex-wrap gap-2">
                            <Button
                                type="button"
                                variant="outline"
                                :disabled="processing || sequenceStepsForm.length >= 20"
                                @click="addSequenceStep('email')"
                            >
                                {{ t('Add Email step', 'Añadir paso Email') }}
                            </Button>
                            <Button
                                type="button"
                                variant="outline"
                                :disabled="processing || sequenceStepsForm.length >= 20"
                                @click="addSequenceStep('wait')"
                            >
                                {{ t('Add Wait step', 'Añadir paso Espera') }}
                            </Button>
                        </div>
                        <Button type="submit" :disabled="processing">{{
                            t('Save sequence as Draft', 'Guardar secuencia como borrador')
                        }}</Button>
                    </Form>
                </DialogContent>
            </Dialog>
        </template>
        <p class="text-xs text-muted-foreground">
            {{ t('Each list shows up to 50 records per page.', 'Cada lista muestra hasta 50 registros por página.') }}
        </p>
    </WorkspaceShell>
</template>
