<script lang="ts" setup>
import { computed, ref } from 'vue';
import { Link, useForm } from '@inertiajs/vue3';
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
import { language, t } from '@/lib/locale';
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

const isOwner = computed(() => props.activeWorkspace.role === 'owner');
const base = computed(() => `/w/${props.activeWorkspace.id}/newsletters`);
const listUrl = (tab: string) => `${base.value}?publicationId=${props.activePublication.id}&tab=${tab}`;
const detailUrl = computed(() => `${base.value}/campaigns/${props.campaign.id}`);

/** Where each finding is fixed. */
const stepTabs: Record<Step, string> = { content: 'drafts', audience: 'subscribers', sender: 'sending' };
const stepLabels: Record<Step, [string, string]> = {
    content: ['Edit the draft', 'Editar el borrador'],
    audience: ['Go to subscribers', 'Ir a suscriptores'],
    sender: ['Go to sending settings', 'Ir a la configuración de envío'],
};
type Copy = { title: [string, string]; detail: [string, string] };
const checkCopy: Record<string, Copy> = {
    no_recipients: {
        title: ['No one would receive this issue', 'Nadie recibiría esta edición'],
        detail: [
            'The publication has no subscribed readers who are not suppressed. Add readers who gave consent first.',
            'La publicación no tiene lectores suscritos que no estén excluidos. Añade primero lectores que hayan dado su consentimiento.',
        ],
    },
    sender_unverified: {
        title: ['The sender domain is not verified', 'El dominio del remitente no está verificado'],
        detail: [
            'Every email would fail. Verify the domain or switch the publication back to the platform sender.',
            'Todos los correos fallarían. Verifica el dominio o vuelve a usar el remitente de la plataforma.',
        ],
    },
    platform_sender: {
        title: ['Sent from the platform sender', 'Se envía desde el remitente de la plataforma'],
        detail: [
            'The publication has no sender of its own, so the global From name and address are used.',
            'La publicación no tiene remitente propio, así que se usan el nombre y la dirección From globales.',
        ],
    },
    large_email: {
        title: ['Close to the size limit', 'Cerca del límite de tamaño'],
        detail: [
            'The issue is over 90 KB. Some mail apps clip messages of about 100 KB.',
            'La edición supera los 90 KB. Algunas aplicaciones de correo recortan los mensajes de unos 100 KB.',
        ],
    },
};
const titleOf = (check: Check) => (checkCopy[check.code] ? t(...checkCopy[check.code].title) : check.code);
const detailOf = (check: Check) => (checkCopy[check.code] ? t(...checkCopy[check.code].detail) : '');

const hasBlockers = computed(() => props.review.blockers.length > 0);
const formatNumber = (value: number) => new Intl.NumberFormat(language.value).format(value);
/** Under 1 KB a rounded kilobyte figure would read as 0, so small messages show bytes. */
const formatSize = (bytes: number) =>
    bytes < 1000
        ? `${formatNumber(bytes)} ${t('bytes', 'bytes')}`
        : `${new Intl.NumberFormat(language.value, { maximumFractionDigits: 1 }).format(bytes / 1000)} KB`;
const senderLabel = computed(() =>
    props.review.sender
        ? `${props.review.sender.fromName} <${props.review.sender.fromEmail}>`
        : t('Platform default sender', 'Remitente predeterminado de la plataforma'),
);
const domainStatus = computed(() => {
    const status = props.review.sender?.domainStatus;
    if (!status) return '';
    return status === 'verified'
        ? t('Domain verified', 'Dominio verificado')
        : t('Domain not verified', 'Dominio sin verificar');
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
    if (errors.review)
        return t(
            'The server found a blocker when you confirmed. Nothing was sent; the review above is up to date.',
            'El servidor encontró un bloqueo al confirmar. No se envió nada; la revisión de arriba está actualizada.',
        );
    if (errors.newsletter)
        return t(
            'That review was out of date: the draft, its sender or its audience changed, it expired, or the issue was already sent. Nothing was sent. The review above is now current; check it and confirm again.',
            'Esa revisión estaba desactualizada: cambió el borrador, su remitente o su audiencia, caducó, o la edición ya se envió. No se envió nada. La revisión de arriba ya está al día; revísala y confirma de nuevo.',
        );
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
    <WorkspaceShell :section="t('Drafts', 'Borradores')" :title="t('Review before sending', 'Revisar antes de enviar')">
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink as-child>
                        <Link :href="listUrl('drafts')">{{ t('Drafts', 'Borradores') }}</Link>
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
                    <BreadcrumbPage>{{ t('Review', 'Revisión') }}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>

        <header class="flex max-w-3xl flex-col gap-1">
            <h1 class="text-2xl font-semibold">{{ t('Review before sending', 'Revisar antes de enviar') }}</h1>
            <p class="text-sm break-words text-muted-foreground">
                {{ campaign.subject }} · {{ activePublication.name }} · {{ t('Revision', 'Revisión') }}
                {{ review.revision }}
            </p>
        </header>

        <div class="grid max-w-3xl gap-4">
            <section v-if="hasBlockers" aria-labelledby="newsletter-review-blockers" class="grid gap-2">
                <h2
                    id="newsletter-review-blockers"
                    class="text-sm font-semibold tracking-wide text-amber-800 uppercase dark:text-amber-300"
                >
                    {{ t('Blockers', 'Bloqueos') }}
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
                        <Link :href="listUrl(stepTabs[check.step])" class="font-medium underline underline-offset-4"
                            >{{ t(...stepLabels[check.step]) }}
                        </Link>
                    </AlertDescription>
                </Alert>
            </section>

            <section
                v-if="review.recommendations.length"
                aria-labelledby="newsletter-review-recommendations"
                class="grid gap-2"
            >
                <h2
                    id="newsletter-review-recommendations"
                    class="text-sm font-semibold tracking-wide text-sky-800 uppercase dark:text-sky-300"
                >
                    {{ t('Recommendations', 'Recomendaciones') }}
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
                        <Link :href="listUrl(stepTabs[check.step])" class="font-medium underline underline-offset-4"
                            >{{ t(...stepLabels[check.step]) }}
                        </Link>
                    </AlertDescription>
                </Alert>
            </section>

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('Summary', 'Resumen') }}</CardTitle>
                    <CardDescription
                        >{{
                            t(
                                'Computed by the server from the saved draft. It checks again when you confirm.',
                                'Calculado por el servidor a partir del borrador guardado. Vuelve a comprobarlo al confirmar.',
                            )
                        }}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3 text-sm sm:grid-cols-2" data-testid="newsletter-review-summary">
                        <div>
                            <dt class="text-muted-foreground">
                                {{ t('Recipients now (estimate)', 'Destinatarios ahora (estimación)') }}
                            </dt>
                            <dd class="text-xl font-semibold tabular-nums">{{ formatNumber(review.recipients) }}</dd>
                            <dd class="text-xs text-muted-foreground">
                                {{
                                    t(
                                        'Subscribed readers of this publication, without suppressed addresses. If more people subscribe before you send, you are asked to review again; anyone who leaves or is suppressed is not sent to. Each address is checked again just before its email goes out.',
                                        'Lectores suscritos de esta publicación, sin direcciones excluidas. Si se suscribe más gente antes de enviar, se te pide revisar de nuevo; a quien se dé de baja o quede excluido no se le envía. Cada dirección se vuelve a comprobar justo antes de enviar su correo.',
                                    )
                                }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Sender', 'Remitente') }}</dt>
                            <dd class="break-words">{{ senderLabel }}</dd>
                            <dd v-if="domainStatus" class="text-xs text-muted-foreground">{{ domainStatus }}</dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Format', 'Formato') }}</dt>
                            <dd>
                                {{
                                    campaign.format === 'blocks'
                                        ? t('Blocks, sent as plain text', 'Bloques, enviado como texto plano')
                                        : t('Plain text', 'Texto plano')
                                }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Email size', 'Tamaño del correo') }}</dt>
                            <dd class="tabular-nums">{{ formatSize(campaign.preview.bytes) }}</dd>
                        </div>
                    </dl>
                    <p class="mt-3 text-sm text-muted-foreground">
                        {{
                            t(
                                'Every email includes an unsubscribe link and a List-Unsubscribe header.',
                                'Cada correo incluye un enlace para darse de baja y una cabecera List-Unsubscribe.',
                            )
                        }}
                    </p>
                </CardContent>
            </Card>

            <NewsletterIssuePreview :campaign="campaign" />

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('Send', 'Enviar') }}</CardTitle>
                    <CardDescription v-if="!isOwner"
                        >{{
                            t(
                                'Only a workspace owner can send. You can prepare the draft and share this review.',
                                'Solo un propietario del espacio puede enviar. Puedes preparar el borrador y compartir esta revisión.',
                            )
                        }}
                    </CardDescription>
                    <CardDescription v-else-if="hasBlockers"
                        >{{ t('Resolve the blockers above to send.', 'Resuelve los bloqueos de arriba para enviar.') }}
                    </CardDescription>
                    <CardDescription v-else
                        >{{
                            t(
                                'Sending starts right away and can’t be undone.',
                                'El envío empieza de inmediato y no se puede deshacer.',
                            )
                        }}
                    </CardDescription>
                </CardHeader>
                <CardContent v-if="isOwner" class="grid gap-3">
                    <div class="flex items-start gap-2">
                        <Checkbox
                            id="newsletter-review-understood"
                            v-model="understood"
                            :disabled="hasBlockers || form.processing"
                        />
                        <Label class="leading-snug font-normal" for="newsletter-review-understood">
                            {{
                                t(
                                    `Send “${campaign.subject}” from ${senderLabel} to up to ${formatNumber(review.recipients)} recipients now.`,
                                    `Enviar «${campaign.subject}» desde ${senderLabel} a un máximo de ${formatNumber(review.recipients)} destinatarios ahora.`,
                                )
                            }}
                        </Label>
                    </div>
                    <p v-if="sendError" class="text-sm text-brand-destructive-text" role="alert">{{ sendError }}</p>
                    <div class="flex flex-wrap gap-2">
                        <Button :disabled="!canSend" type="button" @click="send"
                            >{{ t('Send now', 'Enviar ahora') }}
                        </Button>
                        <Button as-child variant="outline">
                            <Link :href="detailUrl">{{ t('Back to the issue', 'Volver a la edición') }}</Link>
                        </Button>
                    </div>
                </CardContent>
            </Card>
        </div>
    </WorkspaceShell>
</template>
