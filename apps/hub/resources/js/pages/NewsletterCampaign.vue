<script lang="ts" setup>
import { computed } from 'vue';
import { Link } from '@inertiajs/vue3';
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
import { language, t } from '@/lib/locale';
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

const isDraft = computed(() => props.campaign.state === 'draft');
const listTab = computed(() => (isDraft.value ? 'drafts' : 'issues'));
const listLabel = computed(() => (isDraft.value ? t('Drafts', 'Borradores') : t('Issues', 'Ediciones')));
const listUrl = computed(
    () => `/w/${props.activeWorkspace.id}/newsletters?publicationId=${props.activePublication.id}&tab=${listTab.value}`,
);
const reviewUrl = computed(
    () =>
        `/w/${props.activeWorkspace.id}/newsletters/campaigns/${props.campaign.id}/review?publicationId=${props.activePublication.id}`,
);
const stateLabel = computed(() => (isDraft.value ? t('Draft', 'Borrador') : t('Queued', 'En cola')));
const stateVariant = computed(() => (isDraft.value ? 'outline' : 'secondary'));

const formatTime = (seconds: number) =>
    new Intl.DateTimeFormat(language.value, { dateStyle: 'medium', timeStyle: 'short' }).format(
        new Date(seconds * 1000),
    );

const deliveryRows = computed(() => {
    const counts = props.campaign.deliveries;
    return [
        { id: 'sent', label: t('Accepted by mailer', 'Aceptados por el transporte'), value: counts.sent },
        { id: 'pending', label: t('Pending', 'Pendientes'), value: counts.pending },
        { id: 'uncertain', label: t('Uncertain', 'Inciertos'), value: counts.uncertain },
        { id: 'failed', label: t('Failed', 'Fallidos'), value: counts.failed },
        { id: 'suppressed', label: t('Suppressed', 'Excluidos'), value: counts.suppressed },
    ];
});
</script>

<template>
    <WorkspaceShell :section="listLabel" :title="campaign.subject">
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
                {{ activePublication.name }} · {{ t('Revision', 'Revisión') }} {{ campaign.revision }}
            </p>
            <div v-if="isDraft">
                <Button as-child>
                    <Link :href="reviewUrl">{{ t('Review before sending', 'Revisar antes de enviar') }}</Link>
                </Button>
            </div>
        </header>

        <div class="grid max-w-3xl gap-4">
            <NewsletterIssuePreview :campaign="campaign" />

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('Delivery', 'Entrega') }}</CardTitle>
                    <CardDescription v-if="isDraft"
                        >{{
                            t(
                                'Not sent. Delivery counts appear once an owner sends the issue.',
                                'Sin enviar. Los recuentos de entrega aparecen cuando un propietario envía la edición.',
                            )
                        }}
                    </CardDescription>
                    <CardDescription v-else
                        >{{
                            t(
                                'Uncertain deliveries got no clear answer from the mailer and are never resent automatically.',
                                'Las entregas inciertas no recibieron una respuesta clara del transporte y nunca se reenvían automáticamente.',
                            )
                        }}
                    </CardDescription>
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
                    <CardTitle as="h2">{{ t('Send confirmation', 'Confirmación de envío') }}</CardTitle>
                    <CardDescription
                        >{{
                            t(
                                'What the owner confirmed. The issue goes out from this sender even if the publication sender changes later.',
                                'Lo que confirmó el propietario. La edición sale de este remitente aunque el remitente de la publicación cambie después.',
                            )
                        }}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3 text-sm sm:grid-cols-2" data-testid="newsletter-confirmation">
                        <div>
                            <dt class="text-muted-foreground">{{ t('Confirmed', 'Confirmado') }}</dt>
                            <dd>
                                {{ formatTime(campaign.confirmation.at) }}
                                <template v-if="campaign.confirmation.by"> · {{ campaign.confirmation.by }}</template>
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Recipients', 'Destinatarios') }}</dt>
                            <dd class="tabular-nums">{{ campaign.confirmation.recipients }}</dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Sender', 'Remitente') }}</dt>
                            <dd class="break-words">
                                {{
                                    campaign.confirmation.senderEmail
                                        ? `${campaign.confirmation.senderName} <${campaign.confirmation.senderEmail}>`
                                        : t('Platform default sender', 'Remitente predeterminado de la plataforma')
                                }}
                            </dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Reviewed revision', 'Revisión revisada') }}</dt>
                            <dd class="tabular-nums">{{ campaign.confirmation.revision }}</dd>
                        </div>
                    </dl>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('History', 'Historial') }}</CardTitle>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-2 text-sm sm:grid-cols-2">
                        <div>
                            <dt class="text-muted-foreground">{{ t('Created', 'Creado') }}</dt>
                            <dd>{{ formatTime(campaign.createdAt) }}</dd>
                        </div>
                        <div>
                            <dt class="text-muted-foreground">{{ t('Last changed', 'Último cambio') }}</dt>
                            <dd>{{ formatTime(campaign.updatedAt) }}</dd>
                        </div>
                    </dl>
                </CardContent>
            </Card>
        </div>
    </WorkspaceShell>
</template>
