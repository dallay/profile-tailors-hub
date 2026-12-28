<script lang="ts" setup>
import { computed, toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { t } from '@/lib/locale';
import { deliveryRecords, percentOf, type SetupStepId, setupSteps } from '@/lib/newsletter-overview';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { tabUrl } = workspace;
const { analytics, deliverability, activePublication, sender, templates } = toRefs(workspace.props);

const records = computed(() => deliveryRecords(analytics.value));
const activeShare = computed(() => percentOf(analytics.value.activeSubscribers, analytics.value.subscribers));
const sentShare = computed(() => percentOf(analytics.value.sent, records.value));
const needsAttention = computed(() => analytics.value.uncertain + analytics.value.failed);
const providerReports = computed(() => deliverability.value.bounced + deliverability.value.complained);

const steps = computed(() =>
    setupSteps({
        description: activePublication.value.description,
        senderDomainStatus: sender.value?.domainStatus ?? null,
        templates: templates.value.length,
        subscribers: analytics.value.subscribers,
        deliveries: records.value,
    }),
);
const remainingSteps = computed(() => steps.value.filter((step) => !step.done).length);

const stepCopy: Record<SetupStepId, { title: [string, string]; detail: [string, string] }> = {
    identity: {
        title: ['Describe the publication', 'Describe la publicación'],
        detail: [
            'Readers see the description at the top of the public archive.',
            'Los lectores ven la descripción al inicio del archivo público.',
        ],
    },
    sender: {
        title: ['Send from a verified domain', 'Envía desde un dominio verificado'],
        detail: [
            'Until then, issues use the global From name and address.',
            'Mientras tanto, las ediciones usan el nombre y la dirección From globales.',
        ],
    },
    template: {
        title: ['Save a template', 'Guarda una plantilla'],
        detail: [
            'Templates start new drafts and the steps of a welcome sequence.',
            'Las plantillas inician borradores y los pasos de una secuencia de bienvenida.',
        ],
    },
    subscribers: {
        title: ['Add your first subscribers', 'Añade tus primeros suscriptores'],
        detail: [
            'Share the signup form, or add people who gave you consent.',
            'Comparte el formulario o añade personas que dieron su consentimiento.',
        ],
    },
    'first-issue': {
        title: ['Send your first issue', 'Envía tu primera edición'],
        detail: [
            'Write a draft, review it, and send it to confirmed subscribers.',
            'Escribe un borrador, revísalo y envíalo a los suscriptores confirmados.',
        ],
    },
};
</script>

<template>
    <section aria-labelledby="newsletter-health-title" class="grid gap-4">
        <header class="flex flex-wrap items-center justify-between gap-3">
            <div>
                <h2 id="newsletter-health-title" class="text-lg font-semibold">
                    {{ t('Publication health', 'Estado de la publicación') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'All time, from recorded subscribers and delivery states.',
                            'Desde el inicio, con suscriptores y estados de entrega registrados.',
                        )
                    }}
                </p>
            </div>
            <Button as-child>
                <Link :href="tabUrl('drafts')">{{ t('Write a draft', 'Escribir un borrador') }}</Link>
            </Button>
        </header>
        <div class="grid min-w-0 gap-4 @md/main:grid-cols-2 @4xl/main:grid-cols-4">
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground"
                        >{{ t('Active subscribers', 'Suscriptores activos') }}
                    </CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ analytics.activeSubscribers }}</p>
                    <p>
                        <template v-if="activeShare === null"
                            >{{ t('No subscribers recorded yet.', 'Todavía no hay suscriptores registrados.') }}
                        </template>
                        <template v-else
                            >{{ activeShare }}% {{ t('of', 'de') }} {{ analytics.subscribers }}
                            {{ t('recorded', 'registrados') }}
                        </template>
                    </p>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground"
                        >{{ t('Accepted by the mailer', 'Aceptados por el transporte') }}
                    </CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ analytics.sent }}</p>
                    <p>
                        <template v-if="sentShare === null"
                            >{{ t('No deliveries recorded yet.', 'Todavía no hay entregas registradas.') }}
                        </template>
                        <template v-else
                            >{{ sentShare }}% {{ t('of', 'de') }} {{ records }}
                            {{ t('delivery records', 'registros de entrega') }}
                        </template>
                    </p>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground"
                        >{{ t('Needs attention', 'Requiere atención') }}
                    </CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ needsAttention }}</p>
                    <p>
                        {{ analytics.uncertain }} {{ t('uncertain', 'inciertas') }} · {{ analytics.failed }}
                        {{ t('failed', 'fallidas') }} · {{ analytics.pending }} {{ t('pending', 'pendientes') }}
                    </p>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle as="h3" class="text-sm font-medium text-muted-foreground"
                        >{{ t('Bounces and complaints', 'Rebotes y quejas') }}
                    </CardTitle>
                </CardHeader>
                <CardContent class="grid gap-1 text-sm text-muted-foreground">
                    <p class="text-3xl font-semibold text-foreground tabular-nums">{{ providerReports }}</p>
                    <p>
                        {{ analytics.suppressed }}
                        {{ t('deliveries skipped by suppression', 'entregas omitidas por supresión') }}
                    </p>
                </CardContent>
            </Card>
        </div>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Open and click rates are not shown: the current provider data does not include them.',
                    'No se muestran tasas de apertura ni de clics: los datos actuales del proveedor no las incluyen.',
                )
            }}
            <Link :href="tabUrl('deliverability')" class="text-brand-red-text underline"
                >{{ t('Open deliverability', 'Abrir entregabilidad') }}
            </Link>
        </p>
    </section>
    <section aria-labelledby="newsletter-setup-title" class="max-w-3xl">
        <Card>
            <CardHeader>
                <CardTitle id="newsletter-setup-title" as="h2"
                    >{{ t('Set up this publication', 'Configura esta publicación') }}
                </CardTitle>
                <CardDescription>
                    <template v-if="remainingSteps === 0"
                        >{{ t('Every setup step is complete.', 'Todos los pasos están completos.') }}
                    </template>
                    <template v-else
                        >{{ remainingSteps }} {{ t('of', 'de') }} {{ steps.length }}
                        {{ t('steps left', 'pasos pendientes') }}
                    </template>
                </CardDescription>
            </CardHeader>
            <CardContent>
                <ol class="grid gap-2">
                    <li
                        v-for="step in steps"
                        :key="step.id"
                        class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-3"
                    >
                        <div class="min-w-0">
                            <p class="font-medium">{{ t(...stepCopy[step.id].title) }}</p>
                            <p class="text-sm text-muted-foreground">{{ t(...stepCopy[step.id].detail) }}</p>
                        </div>
                        <div class="flex items-center gap-2">
                            <Badge :variant="step.done ? 'secondary' : 'outline'"
                                >{{ step.done ? t('Done', 'Hecho') : t('To do', 'Pendiente') }}
                            </Badge>
                            <Button v-if="!step.done" as-child size="sm" variant="outline">
                                <Link
                                    :aria-label="`${t('Open', 'Abrir')}: ${t(...stepCopy[step.id].title)}`"
                                    :href="tabUrl(step.tab)"
                                    >{{ t('Open', 'Abrir') }}
                                </Link>
                            </Button>
                        </div>
                    </li>
                </ol>
            </CardContent>
        </Card>
    </section>
</template>
