<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, defineAsyncComponent, ref } from 'vue';
import WorkspaceTour from '@/components/dashboard/WorkspaceTour.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { language, t } from '@/lib/locale';

const DashboardExample = defineAsyncComponent(() => import('@/components/dashboard/DashboardExample.vue'));
const showExample = ref(false);

const props = defineProps<{
    platformAdmin: boolean;
    tourAccountId: string;
    activeWorkspace: { id: number; name: string; role: string };
    overview: {
        memberCount: number;
        pendingInvites: number | null;
        recentActivity: { eventId: number; action: string; occurredAt: number }[];
    };
}>();

const actions: Record<string, [string, string]> = {
    subscriber_added: ['Newsletter subscriber added', 'Suscriptor de boletín añadido'],
    subscriber_unsubscribed: ['Newsletter unsubscribe recorded', 'Baja de boletín registrada'],
    newsletter_draft_saved: ['Newsletter draft saved', 'Borrador de boletín guardado'],
    created: ['Workspace created', 'Espacio de trabajo creado'],
    renamed: ['Workspace renamed', 'Nombre del espacio actualizado'],
    member_removed: ['Member removed', 'Miembro eliminado'],
    ownership_transferred: ['Ownership transferred', 'Propiedad transferida'],
    member_left: ['Member left the workspace', 'Miembro salió del espacio'],
    archived: ['Workspace archived', 'Espacio archivado'],
    recovered: ['Workspace restored', 'Espacio restaurado'],
    invitation_issued: ['Invitation created', 'Invitación creada'],
    invitation_accepted: ['Invitation accepted', 'Invitación aceptada'],
    invitation_revoked: ['Invitation revoked', 'Invitación revocada'],
    account_registered: ['Personal workspace provisioned', 'Espacio personal creado'],
};

const dateFormat = computed(() => new Intl.DateTimeFormat(language.value, { dateStyle: 'medium', timeStyle: 'short' }));
function formatActivityTime(timestamp: number) {
    return dateFormat.value.format(new Date(timestamp * 1000));
}
function activityLabel(action: string) {
    const labels = actions[action];
    return labels ? t(...labels) : t('Workspace activity', 'Actividad del espacio');
}
function workspaceUrl() {
    return '/workspaces/' + props.activeWorkspace.id;
}
function publishingUrl() {
    return '/w/' + props.activeWorkspace.id + '/publishing';
}
</script>

<template>
    <WorkspaceShell
        :title="
            showExample ? t('Sample dashboard', 'Panel de ejemplo') : t('Workspace overview', 'Resumen del espacio')
        "
    >
        <template #toolbar>
            <div class="flex flex-wrap items-center gap-2">
                <WorkspaceTour v-if="!showExample" :account-id="tourAccountId" />
                <Button v-if="platformAdmin" as-child variant="outline" size="sm"
                    ><Link href="/platform">{{ t('Platform admin', 'Administración de plataforma') }}</Link></Button
                >
                <Button v-if="showExample" variant="outline" size="sm" @click="showExample = false">{{
                    t('Back to workspace overview', 'Volver al resumen del espacio')
                }}</Button>
                <Button v-else variant="outline" size="sm" @click="showExample = true">{{
                    t('Explore sample dashboard', 'Explorar panel de ejemplo')
                }}</Button>
            </div>
        </template>

        <template v-if="showExample">
            <div class="flex flex-col items-start gap-2">
                <Badge variant="secondary">{{ t('Sample data', 'Datos de ejemplo') }}</Badge>
                <h1 class="text-2xl font-semibold tracking-tight">{{ t('Sample dashboard', 'Panel de ejemplo') }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Explore Dashboard-01 with example data. Changes here are not saved to your workspace.',
                            'Explora Dashboard-01 con datos de ejemplo. Los cambios no se guardan en tu espacio de trabajo.',
                        )
                    }}
                </p>
            </div>
            <DashboardExample />
        </template>

        <template v-else>
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div data-workspace-tour="workspace" class="flex min-w-0 flex-col gap-1">
                    <p class="text-sm text-muted-foreground">{{ t('Current workspace', 'Espacio actual') }}</p>
                    <h1 class="text-2xl font-semibold break-words">{{ activeWorkspace.name }}</h1>
                </div>
                <div class="flex flex-wrap gap-2">
                    <Button as-child>
                        <Link :href="publishingUrl()" data-workspace-tour="publishing">{{
                            t('Create a publication', 'Crear publicación')
                        }}</Link>
                    </Button>
                    <Button as-child variant="outline"
                        ><Link :href="workspaceUrl()" data-workspace-tour="settings">{{
                            t('Workspace settings', 'Configuración del espacio')
                        }}</Link></Button
                    >
                </div>
            </div>

            <section
                :aria-label="t('Workspace metrics', 'Métricas del espacio')"
                class="grid min-w-0 gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4"
            >
                <Card class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>{{ t('Members', 'Miembros') }}</CardDescription
                        ><CardTitle class="text-3xl tabular-nums">{{ overview.memberCount }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">{{
                        t('People with access', 'Personas con acceso')
                    }}</CardFooter>
                </Card>
                <Card v-if="overview.pendingInvites !== null" class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>{{ t('Open invitations', 'Invitaciones pendientes') }}</CardDescription
                        ><CardTitle class="text-3xl tabular-nums">{{ overview.pendingInvites }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">{{
                        t('Waiting for a response', 'Esperando respuesta')
                    }}</CardFooter>
                </Card>
                <Card class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>{{ t('Recent events', 'Eventos recientes') }}</CardDescription
                        ><CardTitle class="text-3xl tabular-nums">{{
                            overview.recentActivity.length
                        }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">{{
                        t('Activity shown below', 'Actividad más abajo')
                    }}</CardFooter>
                </Card>
                <Card class="bg-gradient-to-t from-primary/5 to-card">
                    <CardHeader
                        ><CardDescription>{{ t('Your role', 'Tu rol') }}</CardDescription
                        ><CardTitle class="text-3xl capitalize">{{
                            activeWorkspace.role === 'owner' ? t('Owner', 'Propietario') : t('Member', 'Miembro')
                        }}</CardTitle></CardHeader
                    >
                    <CardFooter class="text-sm text-muted-foreground">{{
                        t('In this workspace', 'En este espacio')
                    }}</CardFooter>
                </Card>
            </section>

            <Card>
                <CardHeader
                    ><CardTitle>{{ t('Recent activity', 'Actividad reciente') }}</CardTitle
                    ><CardDescription>{{
                        t('Events from this workspace only', 'Solo eventos de este espacio')
                    }}</CardDescription></CardHeader
                >
                <CardContent>
                    <Table v-if="overview.recentActivity.length">
                        <TableHeader
                            ><TableRow
                                ><TableHead>{{ t('Activity', 'Actividad') }}</TableHead
                                ><TableHead>{{ t('Time', 'Hora') }}</TableHead></TableRow
                            ></TableHeader
                        >
                        <TableBody>
                            <TableRow v-for="event in overview.recentActivity" :key="event.eventId">
                                <TableCell>{{ activityLabel(event.action) }}</TableCell>
                                <TableCell class="text-muted-foreground"
                                    ><time :datetime="new Date(event.occurredAt * 1000).toISOString()">{{
                                        formatActivityTime(event.occurredAt)
                                    }}</time></TableCell
                                >
                            </TableRow>
                        </TableBody>
                    </Table>
                    <p v-else class="text-sm text-muted-foreground">
                        {{
                            t(
                                'No activity yet. New changes appear when events are processed.',
                                'Todavía no hay actividad. Los cambios aparecerán al procesarse los eventos.',
                            )
                        }}
                    </p>
                </CardContent>
            </Card>
        </template>
    </WorkspaceShell>
</template>
