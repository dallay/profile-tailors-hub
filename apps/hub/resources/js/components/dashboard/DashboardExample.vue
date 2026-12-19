<script setup lang="ts">
// Dashboard-01 example retained separately from the live workspace overview.
import { TrendingDownIcon, TrendingUpIcon } from '@lucide/vue';
import DashboardChart from '@/components/dashboard/DashboardChart.vue';
import DashboardTable from '@/components/dashboard/DashboardTable.vue';
import { Badge } from '@/components/ui/badge';
import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { t } from '@/lib/locale';

const labels: Record<string, [string, string]> = {
    'Active Accounts': ['Active Accounts', 'Cuentas activas'],
    'Acquisition needs attention': ['Acquisition needs attention', 'La adquisición requiere atención'],
    'Down 20% this period': ['Down 20% this period', 'Bajó un 20 % en este período'],
    'Engagement exceeds targets': ['Engagement exceeds targets', 'La interacción supera los objetivos'],
    'Growth Rate': ['Growth Rate', 'Tasa de crecimiento'],
    'New Customers': ['New Customers', 'Nuevos clientes'],
    'Steady performance increase': ['Steady performance increase', 'Crecimiento estable del rendimiento'],
    'Strong user retention': ['Strong user retention', 'Buena retención de usuarios'],
    'Total Revenue': ['Total Revenue', 'Ingresos totales'],
    'Trending up this month': ['Trending up this month', 'Tendencia al alza este mes'],
    'Visitors for the last 6 months': ['Visitors for the last 6 months', 'Visitantes de los últimos 6 meses'],
    'Meets growth projections': ['Meets growth projections', 'Cumple las proyecciones de crecimiento'],
};

function label(value: string) {
    const translation = labels[value];
    return translation ? t(...translation) : value;
}

const metrics = [
    {
        title: 'Total Revenue',
        value: '$1,250.00',
        change: '+12.5%',
        detail: 'Trending up this month',
        note: 'Visitors for the last 6 months',
        direction: 'up',
    },
    {
        title: 'New Customers',
        value: '1,234',
        change: '-20%',
        detail: 'Down 20% this period',
        note: 'Acquisition needs attention',
        direction: 'down',
    },
    {
        title: 'Active Accounts',
        value: '45,678',
        change: '+12.5%',
        detail: 'Strong user retention',
        note: 'Engagement exceeds targets',
        direction: 'up',
    },
    {
        title: 'Growth Rate',
        value: '4.5%',
        change: '+4.5%',
        detail: 'Steady performance increase',
        note: 'Meets growth projections',
        direction: 'up',
    },
];
</script>

<template>
    <div class="flex min-w-0 flex-col gap-6">
        <section
            :aria-label="t('Analytics overview', 'Resumen de analítica')"
            class="grid min-w-0 grid-cols-1 gap-4 @xl/main:grid-cols-2 @4xl/main:grid-cols-4"
        >
            <Card
                v-for="metric in metrics"
                :key="metric.title"
                class="h-[12.5rem] min-w-0 justify-between gap-0 bg-gradient-to-t from-primary/5 to-card pt-1.5"
            >
                <CardHeader class="px-4 pt-4 pb-0">
                    <CardDescription>{{ label(metric.title) }}</CardDescription>
                    <CardTitle class="mt-1 text-3xl font-semibold tabular-nums">
                        {{ metric.value }}
                    </CardTitle>
                    <CardAction>
                        <Badge variant="outline">
                            <TrendingDownIcon v-if="metric.direction === 'down'" class="size-3" aria-hidden="true" />
                            <TrendingUpIcon v-else class="size-3" aria-hidden="true" />
                            {{ metric.change }}
                        </Badge>
                    </CardAction>
                </CardHeader>
                <CardFooter class="mt-auto flex-col items-start gap-1.5 border-0 bg-transparent pt-3 pb-11 text-sm">
                    <div class="flex w-full items-start justify-between gap-2 font-medium">
                        <span class="min-w-0 flex-1">{{ label(metric.detail) }}</span>
                        <TrendingDownIcon
                            v-if="metric.direction === 'down'"
                            class="mt-0.5 size-4 shrink-0"
                            aria-hidden="true"
                        />
                        <TrendingUpIcon v-else class="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                    </div>
                    <div class="text-muted-foreground">{{ label(metric.note) }}</div>
                </CardFooter>
            </Card>
        </section>

        <DashboardChart />
        <DashboardTable />
    </div>
</template>
