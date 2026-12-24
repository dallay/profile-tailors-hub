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
            <Card>
                <CardHeader>
                    <CardTitle as="h2">{{ t('Content', 'Contenido') }}</CardTitle>
                    <CardDescription>{{
                        t(
                            'The plain-text body saved for this issue. Emails also include the unsubscribe footer.',
                            'El cuerpo en texto plano guardado para esta edición. Los correos incluyen además el pie para darse de baja.',
                        )
                    }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <p class="rounded-md border bg-muted/40 p-4 text-sm break-words whitespace-pre-wrap">
                        {{ campaign.body }}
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
