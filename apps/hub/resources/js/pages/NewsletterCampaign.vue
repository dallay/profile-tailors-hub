<script setup lang="ts">
import { computed } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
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
const stateLabel = computed(() => (isDraft.value ? t('Draft', 'Borrador') : t('Queued', 'En cola')));
const stateVariant = computed(() => (isDraft.value ? 'outline' : 'secondary'));

const isBlocks = computed(() => props.campaign.format === 'blocks' && props.campaign.preview.html !== null);
const byteLimit = 100_000;
const formatKilobytes = (bytes: number) =>
    new Intl.NumberFormat(language.value, { maximumFractionDigits: 1 }).format(bytes / 1000);
const sizeLabel = computed(() =>
    t(
        `${formatKilobytes(props.campaign.preview.bytes)} KB of ${formatKilobytes(byteLimit)} KB`,
        `${formatKilobytes(props.campaign.preview.bytes)} KB de ${formatKilobytes(byteLimit)} KB`,
    ),
);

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
                {{ activePublication.name }} · {{ t('Revision', 'Revisión') }} {{ campaign.revision }}
            </p>
        </header>

        <div class="grid max-w-3xl gap-4">
            <Card v-if="isBlocks">
                <CardHeader>
                    <CardTitle as="h2">{{ t('Email preview', 'Vista previa del correo') }}</CardTitle>
                    <CardDescription>{{
                        t(
                            'The layout of the HTML version, rendered by the server from the saved blocks. Emails are still sent as the plain text below; the HTML version is not sent yet. Images from other sites are not loaded here.',
                            'El diseño de la versión HTML, generado por el servidor a partir de los bloques guardados. Los correos se siguen enviando como el texto plano de abajo; la versión HTML aún no se envía. Aquí no se cargan imágenes de otros sitios.',
                        )
                    }}</CardDescription>
                </CardHeader>
                <CardContent class="grid gap-3">
                    <iframe
                        :srcdoc="campaign.preview.html ?? ''"
                        sandbox=""
                        referrerpolicy="no-referrer"
                        loading="lazy"
                        :title="t(`Email preview: ${campaign.subject}`, `Vista previa del correo: ${campaign.subject}`)"
                        class="h-[32rem] w-full rounded-md border bg-white"
                    />
                    <p class="text-sm text-muted-foreground" data-testid="newsletter-email-size">
                        {{ t('Email size', 'Tamaño del correo') }}: {{ sizeLabel }}
                    </p>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{
                        isBlocks ? t('Plain text', 'Texto plano') : t('Content', 'Contenido')
                    }}</CardTitle>
                    <CardDescription v-if="isBlocks">{{
                        t(
                            'The text the server derived from the blocks. This is what emails carry today, with the unsubscribe footer.',
                            'El texto que el servidor obtuvo de los bloques. Es lo que llevan hoy los correos, con el pie para darse de baja.',
                        )
                    }}</CardDescription>
                    <CardDescription v-else>{{
                        t(
                            'The plain-text body saved for this issue. Emails also include the unsubscribe footer.',
                            'El cuerpo en texto plano guardado para esta edición. Los correos incluyen además el pie para darse de baja.',
                        )
                    }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <p class="rounded-md border bg-muted/40 p-4 text-sm break-words whitespace-pre-wrap">
                        {{ campaign.preview.text }}
                    </p>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('Delivery', 'Entrega') }}</CardTitle>
                    <CardDescription v-if="isDraft">{{
                        t(
                            'Not sent. Delivery counts appear once an owner sends the issue.',
                            'Sin enviar. Los recuentos de entrega aparecen cuando un propietario envía la edición.',
                        )
                    }}</CardDescription>
                    <CardDescription v-else>{{
                        t(
                            'Uncertain deliveries got no clear answer from the mailer and are never resent automatically.',
                            'Las entregas inciertas no recibieron una respuesta clara del transporte y nunca se reenvían automáticamente.',
                        )
                    }}</CardDescription>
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
