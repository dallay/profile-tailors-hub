<script lang="ts" setup>
import { Link } from '@inertiajs/vue3';
import { computed, defineAsyncComponent, ref } from 'vue';
import WorkspaceTour from '@/components/dashboard/WorkspaceTour.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { language, t } from '@/lib/locale';

const DashboardExample = defineAsyncComponent(() => import('@/components/dashboard/DashboardExample.vue'));
const showExample = ref(false);

type SuiteProduct = 'social' | 'newsletters' | 'links' | 'feedback';
type AttentionItem =
    | {
          id: string;
          product: 'social';
          kind: 'failed' | 'uncertain' | 'linkedin_disconnected' | 'threads_disconnected';
          network?: 'linkedin' | 'threads';
          count: number;
          href: string;
      }
    | {
          id: string;
          product: 'newsletters';
          kind: 'failed' | 'uncertain';
          count: number;
          href: string;
      };
type UpcomingItem = {
    id: string;
    product: 'social';
    title: string;
    scheduledAt: number;
    timeZone: string | null;
    href: string;
};
type DraftSummary = { id: string; product: 'social' | 'newsletters'; title: string; href: string };
type ProductMetric = {
    id: 'social-published' | 'newsletter-sent' | 'links-clicks';
    product: 'social' | 'newsletters' | 'links';
    value: number;
    period: 'last_7_days' | 'all_time';
};
type QuickAction = {
    id: 'new-social-post' | 'new-newsletter' | 'create-link' | 'open-feedback';
    product: SuiteProduct;
    href: string;
};

const props = defineProps<{
    tourAccountId: string;
    activeWorkspace: { id: string; name: string; role: string };
    overview: {
        memberCount: number;
        pendingInvites: number | null;
        recentActivity: { eventId: string; action: string; occurredAt: number }[];
        suite: {
            attention: AttentionItem[];
            upcoming: UpcomingItem[];
            drafts: DraftSummary[];
            performance: ProductMetric[];
            quickActions: QuickAction[];
        };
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

const productLabels: Record<SuiteProduct, [string, string]> = {
    social: ['Social', 'Social'],
    newsletters: ['Newsletters', 'Newsletters'],
    links: ['Links', 'Enlaces'],
    feedback: ['Feedback', 'Feedback'],
};
const attentionLabels: Record<
    | 'social:failed'
    | 'social:uncertain'
    | 'social:linkedin_disconnected'
    | 'social:threads_disconnected'
    | 'newsletters:failed'
    | 'newsletters:uncertain',
    [string, string]
> = {
    'social:failed': ['Failed social posts', 'Publicaciones sociales fallidas'],
    'social:uncertain': ['Social posts to review', 'Publicaciones sociales por revisar'],
    'social:linkedin_disconnected': ['LinkedIn disconnected', 'LinkedIn desconectado'],
    'social:threads_disconnected': ['Threads disconnected', 'Threads desconectado'],
    'newsletters:failed': ['Failed newsletter deliveries', 'Entregas de boletines fallidas'],
    'newsletters:uncertain': ['Newsletter deliveries to review', 'Entregas de boletines por revisar'],
};
const metricLabels: Record<ProductMetric['id'], [string, string]> = {
    'social-published': ['Posts published', 'Publicaciones enviadas'],
    'newsletter-sent': ['Newsletter deliveries sent', 'Entregas de boletines enviadas'],
    'links-clicks': ['Link clicks', 'Clics en enlaces'],
};
const quickActionLabels: Record<QuickAction['id'], [string, string]> = {
    'new-social-post': ['Create social post', 'Crear publicación social'],
    'new-newsletter': ['Create newsletter', 'Crear boletín'],
    'create-link': ['Create short link', 'Crear enlace corto'],
    'open-feedback': ['Open Margindrop', 'Abrir Margindrop'],
};

const dateFormat = computed(() => new Intl.DateTimeFormat(language.value, { dateStyle: 'medium', timeStyle: 'short' }));

function formatActivityTime(timestamp: number) {
    return dateFormat.value.format(new Date(timestamp * 1000));
}

function activityLabel(action: string) {
    const labels = actions[action];
    return labels ? t(...labels) : t('Workspace activity', 'Actividad del espacio');
}

function productLabel(product: SuiteProduct) {
    return t(...productLabels[product]);
}

function attentionLabel(item: AttentionItem) {
    if (item.product !== 'social') return t(...attentionLabels[`newsletters:${item.kind}`]);
    const label = t(...attentionLabels[`social:${item.kind}`]);
    return item.network ? `${label} · ${item.network === 'threads' ? 'Threads' : 'LinkedIn'}` : label;
}

function metricLabel(metric: ProductMetric) {
    return t(...metricLabels[metric.id]);
}

function metricPeriod(period: ProductMetric['period']) {
    return period === 'last_7_days' ? t('Last 7 days', 'Últimos 7 días') : t('All time', 'Todo el período');
}

function quickActionLabel(action: QuickAction) {
    return t(...quickActionLabels[action.id]);
}

function formatScheduledTime(timestamp: number, timeZone: string | null) {
    const options: Intl.DateTimeFormatOptions = { dateStyle: 'medium', timeStyle: 'short' };
    if (timeZone) options.timeZone = timeZone;
    return new Intl.DateTimeFormat(language.value, options).format(new Date(timestamp * 1000));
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
                <Button v-if="showExample" size="sm" variant="outline" @click="showExample = false"
                    >{{ t('Back to workspace overview', 'Volver al resumen del espacio') }}
                </Button>
                <Button v-else size="sm" variant="outline" @click="showExample = true"
                    >{{ t('Explore sample dashboard', 'Explorar panel de ejemplo') }}
                </Button>
            </div>
        </template>

        <template v-if="showExample">
            <div class="flex flex-col items-start gap-2">
                <Badge variant="secondary">{{ t('Sample data', 'Datos de ejemplo') }}</Badge>
                <h1 class="text-2xl font-semibold tracking-tight">
                    {{ t('Sample dashboard', 'Panel de ejemplo') }}
                </h1>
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
            <header class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">{{ t('Overview', 'Resumen') }}</h1>
                <p class="text-sm text-muted-foreground" data-workspace-tour="workspace">
                    {{ activeWorkspace.name }} ·
                    {{ t('What needs your attention today?', '¿Qué necesita tu atención hoy?') }}
                </p>
            </header>

            <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article>
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle as="h2">{{ t('Needs attention', 'Requiere atención') }}</CardTitle>
                            <CardDescription
                                >{{ t('Items that may need your review.', 'Elementos que pueden necesitar revisión.') }}
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Empty v-if="!overview.suite.attention.length">
                                <EmptyHeader>
                                    <EmptyTitle
                                        >{{ t('Nothing needs attention', 'Nada requiere atención') }}
                                    </EmptyTitle>
                                    <EmptyDescription
                                        >{{
                                            t(
                                                'Failed or uncertain work will appear here.',
                                                'El trabajo fallido o incierto aparecerá aquí.',
                                            )
                                        }}
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                            <ul v-else class="grid gap-2">
                                <li v-for="item in overview.suite.attention" :key="item.id">
                                    <Link
                                        :href="item.href"
                                        class="flex items-center justify-between gap-3 rounded-md border p-3 hover:bg-muted"
                                    >
                                        <span>{{ attentionLabel(item) }}</span>
                                        <Badge variant="secondary">{{ item.count }}</Badge>
                                    </Link>
                                </li>
                            </ul>
                        </CardContent>
                    </Card>
                </article>

                <article>
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle as="h2">{{ t('Upcoming', 'Próximamente') }}</CardTitle>
                            <CardDescription
                                >{{ t('Scheduled work in this workspace.', 'Contenido programado en este espacio.') }}
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Empty v-if="!overview.suite.upcoming.length">
                                <EmptyHeader>
                                    <EmptyTitle>{{ t('No upcoming activity', 'No hay actividad próxima') }}</EmptyTitle>
                                    <EmptyDescription
                                        >{{
                                            t(
                                                'Scheduled Social posts will appear here.',
                                                'Las publicaciones sociales programadas aparecerán aquí.',
                                            )
                                        }}
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                            <ul v-else class="grid gap-2">
                                <li v-for="item in overview.suite.upcoming" :key="item.id">
                                    <Link :href="item.href" class="grid gap-1 rounded-md border p-3 hover:bg-muted">
                                        <span class="font-medium">{{ item.title }}</span>
                                        <time
                                            :datetime="new Date(item.scheduledAt * 1000).toISOString()"
                                            class="text-sm text-muted-foreground"
                                        >
                                            {{ formatScheduledTime(item.scheduledAt, item.timeZone) }}
                                        </time>
                                    </Link>
                                </li>
                            </ul>
                        </CardContent>
                    </Card>
                </article>

                <article>
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle as="h2">{{ t('Continue working', 'Continuar trabajando') }}</CardTitle>
                            <CardDescription
                                >{{
                                    t(
                                        'Drafts from products in this workspace.',
                                        'Borradores de los productos de este espacio.',
                                    )
                                }}
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Empty v-if="!overview.suite.drafts.length">
                                <EmptyHeader>
                                    <EmptyTitle>{{ t('No drafts yet', 'Todavía no hay borradores') }}</EmptyTitle>
                                    <EmptyDescription
                                        >{{
                                            t(
                                                'Social and Newsletter drafts will appear here.',
                                                'Los borradores de Social y Newsletters aparecerán aquí.',
                                            )
                                        }}
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                            <ul v-else class="grid gap-2">
                                <li v-for="draft in overview.suite.drafts" :key="draft.id">
                                    <Link
                                        :href="draft.href"
                                        class="flex items-center justify-between gap-3 rounded-md border p-3 hover:bg-muted"
                                    >
                                        <span class="min-w-0 truncate font-medium">{{ draft.title }}</span>
                                        <Badge variant="outline">{{ productLabel(draft.product) }}</Badge>
                                    </Link>
                                </li>
                            </ul>
                        </CardContent>
                    </Card>
                </article>

                <article>
                    <Card class="h-full">
                        <CardHeader>
                            <CardTitle as="h2">{{ t('Performance', 'Rendimiento') }}</CardTitle>
                            <CardDescription
                                >{{
                                    t(
                                        'Real product metrics and their reporting periods.',
                                        'Métricas reales de los productos y sus períodos.',
                                    )
                                }}
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Empty v-if="!overview.suite.performance.length">
                                <EmptyHeader>
                                    <EmptyTitle
                                        >{{ t('No performance data yet', 'Todavía no hay datos de rendimiento') }}
                                    </EmptyTitle>
                                    <EmptyDescription
                                        >{{
                                            t(
                                                'Performance data will appear when products have activity.',
                                                'Los datos aparecerán cuando los productos tengan actividad.',
                                            )
                                        }}
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                            <dl v-else class="grid gap-4 sm:grid-cols-2">
                                <div
                                    v-for="metric in overview.suite.performance"
                                    :key="metric.id"
                                    class="rounded-md border p-3"
                                >
                                    <dt class="text-sm text-muted-foreground">{{ metricLabel(metric) }}</dt>
                                    <dd class="mt-1 text-2xl font-semibold tabular-nums">{{ metric.value }}</dd>
                                    <dd class="mt-1 text-xs text-muted-foreground">
                                        {{ metricPeriod(metric.period) }}
                                    </dd>
                                </div>
                            </dl>
                        </CardContent>
                    </Card>
                </article>
            </div>

            <div class="grid gap-3">
                <h2 id="quick-actions-title" class="text-lg font-semibold">
                    {{ t('Quick actions', 'Acciones rápidas') }}
                </h2>
                <ul class="grid gap-2 sm:grid-cols-2 @4xl/main:grid-cols-4">
                    <li v-for="action in overview.suite.quickActions" :key="action.id">
                        <Button as-child class="w-full justify-start" variant="outline">
                            <Link
                                :data-workspace-tour="action.id === 'new-social-post' ? 'publishing' : undefined"
                                :href="action.href"
                                >{{ quickActionLabel(action) }}
                            </Link>
                        </Button>
                    </li>
                </ul>
            </div>

            <div class="grid gap-4">
                <h2 id="workspace-metrics-title" class="text-lg font-semibold">
                    {{ t('Workspace context', 'Contexto del espacio') }}
                </h2>
                <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2 @4xl/main:grid-cols-4">
                    <article>
                        <Card class="bg-gradient-to-t from-primary/5 to-card">
                            <CardHeader>
                                <CardDescription>{{ t('Members', 'Miembros') }}</CardDescription>
                                <CardTitle class="text-3xl tabular-nums">{{ overview.memberCount }}</CardTitle>
                            </CardHeader>
                            <CardFooter class="text-sm text-muted-foreground"
                                >{{ t('People with access', 'Personas con acceso') }}
                            </CardFooter>
                        </Card>
                    </article>
                    <article v-if="overview.pendingInvites !== null">
                        <Card class="bg-gradient-to-t from-primary/5 to-card">
                            <CardHeader>
                                <CardDescription
                                    >{{ t('Open invitations', 'Invitaciones pendientes') }}
                                </CardDescription>
                                <CardTitle class="text-3xl tabular-nums">{{ overview.pendingInvites }}</CardTitle>
                            </CardHeader>
                            <CardFooter class="text-sm text-muted-foreground"
                                >{{ t('Waiting for a response', 'Esperando respuesta') }}
                            </CardFooter>
                        </Card>
                    </article>
                    <article>
                        <Card class="bg-gradient-to-t from-primary/5 to-card">
                            <CardHeader>
                                <CardDescription>{{ t('Recent events', 'Eventos recientes') }}</CardDescription>
                                <CardTitle class="text-3xl tabular-nums"
                                    >{{ overview.recentActivity.length }}
                                </CardTitle>
                            </CardHeader>
                            <CardFooter class="text-sm text-muted-foreground"
                                >{{ t('Activity shown below', 'Actividad más abajo') }}
                            </CardFooter>
                        </Card>
                    </article>
                    <article>
                        <Card class="bg-gradient-to-t from-primary/5 to-card">
                            <CardHeader>
                                <CardDescription>{{ t('Your role', 'Tu rol') }}</CardDescription>
                                <CardTitle class="text-3xl capitalize"
                                    >{{
                                        activeWorkspace.role === 'owner'
                                            ? t('Owner', 'Propietario')
                                            : t('Member', 'Miembro')
                                    }}
                                </CardTitle>
                            </CardHeader>
                            <CardFooter class="text-sm text-muted-foreground"
                                >{{ t('In this workspace', 'En este espacio') }}
                            </CardFooter>
                        </Card>
                    </article>
                </div>
            </div>

            <article>
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Recent activity', 'Actividad reciente') }}</CardTitle>
                        <CardDescription
                            >{{ t('Events from this workspace only', 'Solo eventos de este espacio') }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Table v-if="overview.recentActivity.length">
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{{ t('Activity', 'Actividad') }}</TableHead>
                                    <TableHead>{{ t('Time', 'Hora') }}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                <TableRow v-for="event in overview.recentActivity" :key="event.eventId">
                                    <TableCell>{{ activityLabel(event.action) }}</TableCell>
                                    <TableCell class="text-muted-foreground">
                                        <time :datetime="new Date(event.occurredAt * 1000).toISOString()"
                                            >{{ formatActivityTime(event.occurredAt) }}
                                        </time>
                                    </TableCell>
                                </TableRow>
                            </TableBody>
                        </Table>
                        <Empty v-else>
                            <EmptyHeader>
                                <EmptyTitle>{{ t('No activity yet', 'Todavía no hay actividad') }}</EmptyTitle>
                                <EmptyDescription
                                    >{{
                                        t(
                                            'New changes appear when events are processed.',
                                            'Los cambios aparecerán al procesarse los eventos.',
                                        )
                                    }}
                                </EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                    </CardContent>
                </Card>
            </article>
        </template>
    </WorkspaceShell>
</template>
