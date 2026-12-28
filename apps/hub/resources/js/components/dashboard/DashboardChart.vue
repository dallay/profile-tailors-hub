<script lang="ts" setup>
import { computed, ref } from 'vue';
import { VisArea, VisAxis, VisLine, VisXYContainer } from '@unovis/vue';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { filterVisitorsByRange, type VisitorRange } from '@/lib/dashboard-chart';
import { language, t } from '@/lib/locale';

type VisitorPoint = {
    date: Date;
    mobile: number;
    desktop: number;
};

const visitorValues: [desktop: number, mobile: number][] = [
    [222, 150],
    [97, 180],
    [167, 120],
    [242, 260],
    [373, 290],
    [301, 340],
    [245, 180],
    [409, 320],
    [59, 110],
    [261, 190],
    [327, 350],
    [292, 210],
    [342, 380],
    [137, 220],
    [120, 170],
    [138, 190],
    [446, 360],
    [364, 410],
    [243, 180],
    [89, 150],
    [137, 200],
    [224, 170],
    [138, 230],
    [387, 290],
    [215, 250],
    [75, 130],
    [383, 420],
    [122, 180],
    [315, 240],
    [454, 380],
    [165, 220],
    [293, 310],
    [247, 190],
    [385, 420],
    [481, 390],
    [498, 520],
    [388, 300],
    [149, 210],
    [227, 180],
    [293, 330],
    [335, 270],
    [197, 240],
    [197, 160],
    [448, 490],
    [473, 380],
    [338, 400],
    [499, 420],
    [315, 350],
    [235, 180],
    [177, 230],
    [82, 140],
    [81, 120],
    [252, 290],
    [294, 220],
    [201, 250],
    [213, 170],
    [420, 460],
    [233, 190],
    [78, 130],
    [340, 280],
    [178, 230],
    [178, 200],
    [470, 410],
    [103, 160],
    [439, 380],
    [88, 140],
    [294, 250],
    [323, 370],
    [385, 320],
    [438, 480],
    [155, 200],
    [92, 150],
    [492, 420],
    [81, 130],
    [426, 380],
    [307, 350],
    [371, 310],
    [475, 520],
    [107, 170],
    [341, 290],
    [408, 450],
    [169, 210],
    [317, 270],
    [480, 530],
    [132, 180],
    [141, 190],
    [434, 380],
    [448, 490],
    [149, 200],
    [103, 160],
    [446, 400],
];

const visitorHistory: VisitorPoint[] = visitorValues.map(([desktop, mobile], index) => ({
    date: new Date(Date.UTC(2024, 3, 1 + index)),
    desktop,
    mobile,
}));

const ranges: { value: VisitorRange; label: [string, string] }[] = [
    { value: '90d', label: ['Last 3 months', 'Últimos 3 meses'] },
    { value: '30d', label: ['Last 30 days', 'Últimos 30 días'] },
    { value: '7d', label: ['Last 7 days', 'Últimos 7 días'] },
];

const rangeDescriptions: Record<VisitorRange, [string, string]> = {
    '90d': ['3 months', '3 meses'],
    '30d': ['30 days', '30 días'],
    '7d': ['7 days', '7 días'],
};

const period = ref<VisitorRange>('90d');
const referenceDate = new Date(Date.UTC(2024, 5, 30));
const chartData = computed(() => filterVisitorsByRange(visitorHistory, period.value, referenceDate));
const periodDescription = computed(() => {
    const [en, es] = rangeDescriptions[period.value];
    return t(`Showing total visitors for the last ${en}`, `Total de visitantes de los últimos ${es}`);
});
const xTicks = computed(() => {
    if (period.value === '90d') return [0, 12, 24, 35, 47, 58, 70, 81];

    const lastIndex = chartData.value.length - 1;
    const tickCount = Math.min(7, lastIndex);

    return Array.from({ length: tickCount + 1 }, (_value, index) =>
        tickCount === 0 ? 0 : Math.round((index * lastIndex) / tickCount),
    );
});

const seriesAccessors = [getMobile, getDesktop];
const seriesColors = ['var(--dashboard-chart-mobile)', 'var(--dashboard-chart-desktop)'];
const yTicks = [0, 150, 300, 450, 600];

function getX(_point: VisitorPoint, index: number) {
    return index;
}

function getMobile(point: VisitorPoint) {
    return point.mobile;
}

function getDesktop(point: VisitorPoint) {
    return point.desktop;
}

function formatDate(value: number | Date) {
    if (typeof value !== 'number') return '';

    const date = chartData.value[Math.round(value)]?.date;
    return date?.toLocaleDateString(language.value, { month: 'short', day: 'numeric', timeZone: 'UTC' }) ?? '';
}

function hideVisitorCount() {
    return '';
}
</script>

<template>
    <Card class="dashboard-chart min-w-0 min-h-[26.5rem] pt-0">
        <CardHeader class="flex items-center gap-2 border-b border-border/70 px-5 py-5 sm:flex-row sm:px-6">
            <div class="grid flex-1 gap-1">
                <CardTitle id="visitor-chart-title"
                    >{{ t('Area Chart - Interactive', 'Gráfico de área interactivo') }}
                </CardTitle>
                <CardDescription>{{ periodDescription }}</CardDescription>
            </div>

            <label class="sr-only" for="visitor-period">{{ t('Chart range', 'Rango del gráfico') }}</label>
            <select
                id="visitor-period"
                v-model="period"
                class="h-9 w-40 rounded-lg border border-input bg-background px-3 text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
                <option v-for="range in ranges" :key="range.value" :value="range.value">
                    {{ t(...range.label) }}
                </option>
            </select>
        </CardHeader>

        <CardContent class="relative min-w-0 px-3 pt-5 pb-4">
            <figure aria-describedby="visitor-chart-description" aria-labelledby="visitor-chart-title" class="min-w-0">
                <VisXYContainer
                    :data="chartData"
                    :height="280"
                    :margin="{ top: 12, right: 8, bottom: 28, left: 10 }"
                    :y-domain="[0, 600]"
                >
                    <VisArea :color="seriesColors[0]" :opacity="0.16" :x="getX" :y="getMobile" />
                    <VisArea :color="seriesColors[1]" :opacity="0.12" :x="getX" :y="getDesktop" />
                    <VisLine :color="seriesColors" :line-width="2" :x="getX" :y="seriesAccessors" />
                    <VisAxis
                        :domain-line="false"
                        :grid-line="false"
                        :tick-format="formatDate"
                        :tick-line="false"
                        :tick-text-color="'var(--muted-foreground)'"
                        :tick-text-font-size="'11px'"
                        :tick-values="xTicks"
                        type="x"
                    />
                    <VisAxis
                        :domain-line="false"
                        :grid-line="true"
                        :tick-format="hideVisitorCount"
                        :tick-line="false"
                        :tick-text-color="'transparent'"
                        :tick-values="yTicks"
                        type="y"
                    />
                </VisXYContainer>
                <figcaption id="visitor-chart-description" class="sr-only">
                    {{
                        t(
                            `${periodDescription} by mobile and desktop devices. Use the range selector to change the chart.`,
                            `${periodDescription} por dispositivo móvil y computadora. Usa el selector de rango para cambiar el gráfico.`,
                        )
                    }}
                </figcaption>
            </figure>
            <div aria-hidden="true" class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-5 text-xs">
                <span class="inline-flex items-center gap-2">
                    <span class="size-2 rounded-sm bg-[var(--dashboard-chart-mobile)]"></span>
                    {{ t('Mobile', 'Móvil') }}
                </span>
                <span class="inline-flex items-center gap-2">
                    <span class="size-2 rounded-sm bg-[var(--dashboard-chart-desktop)]"></span>
                    {{ t('Desktop', 'Computadora') }}
                </span>
            </div>
        </CardContent>
    </Card>
</template>

<style>
.dashboard-chart {
    --dashboard-chart-mobile: oklch(0.7 0.16 161);
    --dashboard-chart-desktop: oklch(0.57 0.14 160);
    --vis-axis-grid-color: var(--border);
    --vis-axis-grid-opacity: 0.7;
}
</style>
