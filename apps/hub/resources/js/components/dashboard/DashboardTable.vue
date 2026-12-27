<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import {
    ChevronDownIcon,
    ChevronFirstIcon,
    ChevronLastIcon,
    ChevronLeftIcon,
    ChevronRightIcon,
    EllipsisIcon,
    GripVerticalIcon,
    PlusIcon,
    SlidersHorizontalIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader } from '@/components/ui/card';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';

type DocumentStatus = 'Done' | 'In Process';

type DocumentRow = {
    id: number;
    header: string;
    sectionType: string;
    status: DocumentStatus;
    target: number;
    limit: number;
    reviewer: string;
};

type ColumnKey = 'header' | 'sectionType' | 'status' | 'target' | 'limit' | 'reviewer';
type TableView = 'Outline' | 'Past Performance' | 'Key Personnel' | 'Focus Documents';

const tableViews: { label: TableView; count?: number }[] = [
    { label: 'Outline' },
    { label: 'Past Performance' },
    { label: 'Key Personnel', count: 3 },
    { label: 'Focus Documents', count: 2 },
];

const textLabels: Record<string, [string, string]> = {
    Accessibility: ['Accessibility', 'Accesibilidad'],
    'Advanced Algorithms and Machine Learning': [
        'Advanced Algorithms and Machine Learning',
        'Algoritmos avanzados y aprendizaje automático',
    ],
    Appendix: ['Appendix', 'Apéndice'],
    'Appendix A': ['Appendix A', 'Apéndice A'],
    'Appendix B': ['Appendix B', 'Apéndice B'],
    'Assign reviewer': ['Assign reviewer', 'Asignar revisor'],
    'Add Section': ['Add Section', 'Añadir sección'],
    'Cover page': ['Cover page', 'Portada'],
    'Cost Proposal': ['Cost Proposal', 'Propuesta de costos'],
    Capabilities: ['Capabilities', 'Capacidades'],
    Conclusion: ['Conclusion', 'Conclusión'],
    'Data Migration': ['Data Migration', 'Migración de datos'],
    'Deployment Plan': ['Deployment Plan', 'Plan de despliegue'],
    Design: ['Design', 'Diseño'],
    Done: ['Done', 'Completado'],
    'Document sections table. Scroll horizontally to view all columns.': [
        'Document sections table. Scroll horizontally to view all columns.',
        'Tabla de secciones del documento. Desplázate horizontalmente para ver todas las columnas.',
    ],
    'Document sections, their status, targets, limits, and reviewers': [
        'Document sections, their status, targets, limits, and reviewers',
        'Secciones del documento, estado, objetivos, límites y revisores',
    ],
    'Duplicate section': ['Duplicate section', 'Duplicar sección'],
    'Executive summary': ['Executive summary', 'Resumen ejecutivo'],
    'Focus Documents': ['Focus Documents', 'Documentos prioritarios'],
    Glossary: ['Glossary', 'Glosario'],
    Header: ['Header', 'Encabezado'],
    'In Process': ['In Process', 'En proceso'],
    'Innovation and Advantages': ['Innovation and Advantages', 'Innovación y ventajas'],
    'Integration with existing systems': ['Integration with existing systems', 'Integración con sistemas existentes'],
    'Key Personnel': ['Key Personnel', 'Personal clave'],
    Limit: ['Limit', 'Límite'],
    'New section': ['New section', 'Nueva sección'],
    Narrative: ['Narrative', 'Narrativa'],
    'No document sections found.': ['No document sections found.', 'No se encontraron secciones del documento.'],
    Outline: ['Outline', 'Esquema'],
    'Past Performance': ['Past Performance', 'Experiencia previa'],
    'Product Roadmap': ['Product Roadmap', 'Hoja de ruta del producto'],
    'Quality Assurance Plan': ['Quality Assurance Plan', 'Plan de garantía de calidad'],
    References: ['References', 'Referencias'],
    Reviewer: ['Reviewer', 'Revisor'],
    'Risk Management': ['Risk Management', 'Gestión de riesgos'],
    'Section Type': ['Section Type', 'Tipo de sección'],
    'Security and Compliance': ['Security and Compliance', 'Seguridad y cumplimiento'],
    'Service Level Agreement': ['Service Level Agreement', 'Acuerdo de nivel de servicio'],
    Status: ['Status', 'Estado'],
    'Table of contents': ['Table of contents', 'Tabla de contenido'],
    Target: ['Target', 'Objetivo'],
    'Technical approach': ['Technical approach', 'Enfoque técnico'],
    'Technical content': ['Technical content', 'Contenido técnico'],
    'Testing Strategy': ['Testing Strategy', 'Estrategia de pruebas'],
    'Training and Support': ['Training and Support', 'Capacitación y soporte'],
    'Evaluation Criteria': ['Evaluation Criteria', 'Criterios de evaluación'],
    'Implementation Schedule': ['Implementation Schedule', 'Cronograma de implementación'],
    "Overview of EMR's Innovative Solutions": [
        "Overview of EMR's Innovative Solutions",
        'Resumen de las soluciones innovadoras de EMR',
    ],
};

function localizedText(value: string) {
    const copy = value.endsWith(' copy');
    const base = copy ? value.slice(0, -5) : value;
    const translation = textLabels[base];
    if (!translation) return value;
    return copy ? t(`${translation[0]} copy`, `${translation[1]} copia`) : t(...translation);
}

const columns: { key: ColumnKey; label: string }[] = [
    { key: 'header', label: 'Header' },
    { key: 'sectionType', label: 'Section Type' },
    { key: 'status', label: 'Status' },
    { key: 'target', label: 'Target' },
    { key: 'limit', label: 'Limit' },
    { key: 'reviewer', label: 'Reviewer' },
];

const reviewers = ['Eddie Lake', 'Jamik Tashpulatov', 'Nadia Patel', 'Assign reviewer'];

const rows = ref<DocumentRow[]>([
    {
        id: 1,
        header: 'Cover page',
        sectionType: 'Cover page',
        status: 'In Process',
        target: 18,
        limit: 5,
        reviewer: 'Eddie Lake',
    },
    {
        id: 2,
        header: 'Table of contents',
        sectionType: 'Table of contents',
        status: 'Done',
        target: 29,
        limit: 24,
        reviewer: 'Eddie Lake',
    },
    {
        id: 3,
        header: 'Executive summary',
        sectionType: 'Narrative',
        status: 'Done',
        target: 10,
        limit: 13,
        reviewer: 'Eddie Lake',
    },
    {
        id: 4,
        header: 'Technical approach',
        sectionType: 'Narrative',
        status: 'Done',
        target: 27,
        limit: 23,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 5,
        header: 'Design',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 2,
        limit: 16,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 6,
        header: 'Capabilities',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 20,
        limit: 8,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 7,
        header: 'Integration with existing systems',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 19,
        limit: 21,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 8,
        header: 'Innovation and Advantages',
        sectionType: 'Narrative',
        status: 'Done',
        target: 25,
        limit: 26,
        reviewer: 'Assign reviewer',
    },
    {
        id: 9,
        header: "Overview of EMR's Innovative Solutions",
        sectionType: 'Technical content',
        status: 'Done',
        target: 7,
        limit: 23,
        reviewer: 'Assign reviewer',
    },
    {
        id: 10,
        header: 'Advanced Algorithms and Machine Learning',
        sectionType: 'Narrative',
        status: 'Done',
        target: 30,
        limit: 28,
        reviewer: 'Assign reviewer',
    },
    {
        id: 11,
        header: 'Past Performance',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 22,
        limit: 25,
        reviewer: 'Nadia Patel',
    },
    {
        id: 12,
        header: 'Key Personnel',
        sectionType: 'Technical content',
        status: 'Done',
        target: 12,
        limit: 18,
        reviewer: 'Nadia Patel',
    },
    {
        id: 13,
        header: 'Quality Assurance Plan',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 16,
        limit: 20,
        reviewer: 'Assign reviewer',
    },
    {
        id: 14,
        header: 'Security and Compliance',
        sectionType: 'Technical content',
        status: 'Done',
        target: 24,
        limit: 26,
        reviewer: 'Eddie Lake',
    },
    {
        id: 15,
        header: 'Implementation Schedule',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 14,
        limit: 19,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 16,
        header: 'Risk Management',
        sectionType: 'Narrative',
        status: 'Done',
        target: 11,
        limit: 15,
        reviewer: 'Assign reviewer',
    },
    {
        id: 17,
        header: 'Training and Support',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 9,
        limit: 12,
        reviewer: 'Nadia Patel',
    },
    {
        id: 18,
        header: 'Data Migration',
        sectionType: 'Technical content',
        status: 'Done',
        target: 21,
        limit: 24,
        reviewer: 'Eddie Lake',
    },
    {
        id: 19,
        header: 'Service Level Agreement',
        sectionType: 'Narrative',
        status: 'Done',
        target: 8,
        limit: 10,
        reviewer: 'Assign reviewer',
    },
    {
        id: 20,
        header: 'Accessibility',
        sectionType: 'Technical content',
        status: 'In Process',
        target: 17,
        limit: 22,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 21,
        header: 'Evaluation Criteria',
        sectionType: 'Narrative',
        status: 'Done',
        target: 13,
        limit: 16,
        reviewer: 'Nadia Patel',
    },
    {
        id: 22,
        header: 'Cost Proposal',
        sectionType: 'Narrative',
        status: 'In Process',
        target: 23,
        limit: 28,
        reviewer: 'Assign reviewer',
    },
    {
        id: 23,
        header: 'Appendix A',
        sectionType: 'Appendix',
        status: 'Done',
        target: 5,
        limit: 8,
        reviewer: 'Eddie Lake',
    },
    {
        id: 24,
        header: 'Appendix B',
        sectionType: 'Appendix',
        status: 'In Process',
        target: 6,
        limit: 9,
        reviewer: 'Assign reviewer',
    },
    {
        id: 25,
        header: 'Glossary',
        sectionType: 'Appendix',
        status: 'Done',
        target: 4,
        limit: 6,
        reviewer: 'Nadia Patel',
    },
    {
        id: 26,
        header: 'References',
        sectionType: 'Appendix',
        status: 'Done',
        target: 7,
        limit: 11,
        reviewer: 'Eddie Lake',
    },
    {
        id: 27,
        header: 'Product Roadmap',
        sectionType: 'Technical content',
        status: 'In Process',
        target: 18,
        limit: 20,
        reviewer: 'Jamik Tashpulatov',
    },
    {
        id: 28,
        header: 'Testing Strategy',
        sectionType: 'Narrative',
        status: 'Done',
        target: 15,
        limit: 19,
        reviewer: 'Nadia Patel',
    },
    {
        id: 29,
        header: 'Deployment Plan',
        sectionType: 'Technical content',
        status: 'In Process',
        target: 12,
        limit: 16,
        reviewer: 'Assign reviewer',
    },
    {
        id: 30,
        header: 'Conclusion',
        sectionType: 'Narrative',
        status: 'Done',
        target: 6,
        limit: 8,
        reviewer: 'Eddie Lake',
    },
]);

const activeView = ref<TableView>('Outline');
const customizeOpen = ref(false);
const page = ref(1);
const pageSize = ref(10);
const selectedIds = ref<number[]>([]);
const openRowActions = ref<number | null>(null);
const visibleColumns = ref<ColumnKey[]>(columns.map((column) => column.key));

const filteredRows = computed(() => {
    return rows.value.filter((row) => {
        const matchesView =
            activeView.value === 'Outline' ||
            (activeView.value === 'Past Performance' && row.header.toLowerCase().includes('performance')) ||
            (activeView.value === 'Key Personnel' && row.reviewer !== 'Assign reviewer') ||
            (activeView.value === 'Focus Documents' &&
                ['Innovation and Advantages', "Overview of EMR's Innovative Solutions"].includes(row.header));

        return matchesView;
    });
});

const pageCount = computed(() => Math.max(1, Math.ceil(filteredRows.value.length / pageSize.value)));
const pageRows = computed(() =>
    filteredRows.value.slice((page.value - 1) * pageSize.value, page.value * pageSize.value),
);
const pageSelectedCount = computed(() => pageRows.value.filter((row) => selectedIds.value.includes(row.id)).length);
const allPageRowsSelected = computed(
    () => pageRows.value.length > 0 && pageSelectedCount.value === pageRows.value.length,
);
const somePageRowsSelected = computed(() => pageSelectedCount.value > 0 && !allPageRowsSelected.value);
const selectionSummary = computed(() =>
    t(
        `${selectedIds.value.length} of ${rows.value.length} row(s) selected.`,
        `${selectedIds.value.length} de ${rows.value.length} filas seleccionadas.`,
    ),
);
const columnSpan = computed(() => visibleColumns.value.length + 3);

watch([activeView, pageSize], () => {
    page.value = 1;
});

watch(pageCount, (count) => {
    if (page.value > count) page.value = count;
});

function toggleRow(rowId: number) {
    selectedIds.value = selectedIds.value.includes(rowId)
        ? selectedIds.value.filter((selectedId) => selectedId !== rowId)
        : [...selectedIds.value, rowId];
}

function togglePageRows() {
    const pageIds = pageRows.value.map((row) => row.id);

    selectedIds.value = allPageRowsSelected.value
        ? selectedIds.value.filter((selectedId) => !pageIds.includes(selectedId))
        : [...new Set([...selectedIds.value, ...pageIds])];
}

function toggleColumn(column: ColumnKey) {
    visibleColumns.value = visibleColumns.value.includes(column)
        ? visibleColumns.value.filter((visibleColumn) => visibleColumn !== column)
        : [...visibleColumns.value, column];
}

async function addSection() {
    const nextId = Math.max(0, ...rows.value.map((row) => row.id)) + 1;
    rows.value = [
        ...rows.value,
        {
            id: nextId,
            header: 'New section',
            sectionType: 'Narrative',
            status: 'In Process',
            target: 0,
            limit: 0,
            reviewer: 'Assign reviewer',
        },
    ];
    activeView.value = 'Outline';
    await nextTick();
    page.value = pageCount.value;
}

async function duplicateSection(row: DocumentRow) {
    const copy = {
        ...row,
        id: Math.max(...rows.value.map((currentRow) => currentRow.id)) + 1,
        header: `${row.header} copy`,
    };
    rows.value = [...rows.value, copy];
    activeView.value = 'Outline';
    openRowActions.value = null;
    await nextTick();
    page.value = pageCount.value;
}

function removeSection(rowId: number) {
    rows.value = rows.value.filter((row) => row.id !== rowId);
    selectedIds.value = selectedIds.value.filter((selectedId) => selectedId !== rowId);
    openRowActions.value = null;
}

function closeActionsWhenFocusLeaves(event: FocusEvent) {
    const container = event.currentTarget as HTMLElement;
    if (!container.contains(event.relatedTarget as Node | null)) openRowActions.value = null;
}

defineExpose({ addSection });
</script>

<template>
    <Card id="document-table" class="min-w-0 gap-0 pt-0">
        <CardHeader class="gap-4 px-0 pt-0 pb-5">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="inline-flex min-w-0 flex-wrap items-center gap-1 rounded-lg bg-muted p-1">
                    <Button
                        v-for="view in tableViews"
                        :key="view.label"
                        :variant="activeView === view.label ? 'outline' : 'ghost'"
                        size="sm"
                        class="h-8 px-3 text-xs"
                        :aria-pressed="activeView === view.label"
                        @click="activeView = view.label"
                    >
                        {{ localizedText(view.label) }}
                        <span
                            v-if="view.count"
                            class="ml-1 rounded-md bg-muted px-1.5 py-0.5 text-xs text-muted-foreground"
                        >
                            {{ view.count }}
                        </span>
                    </Button>
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <div class="relative">
                        <Button
                            variant="outline"
                            size="sm"
                            :aria-expanded="customizeOpen"
                            aria-controls="column-visibility"
                            @click="customizeOpen = !customizeOpen"
                        >
                            <SlidersHorizontalIcon data-icon="inline-start" aria-hidden="true" />
                            {{ t('Customize Columns', 'Personalizar columnas') }}
                            <ChevronDownIcon data-icon="inline-end" aria-hidden="true" />
                        </Button>

                        <fieldset
                            v-if="customizeOpen"
                            id="column-visibility"
                            class="absolute right-0 z-20 mt-2 grid w-56 gap-2 rounded-lg border border-border bg-popover p-3 text-popover-foreground shadow-lg"
                        >
                            <legend class="px-1 text-sm font-medium">
                                {{ t('Visible columns', 'Columnas visibles') }}
                            </legend>
                            <label
                                v-for="column in columns"
                                :key="column.key"
                                class="flex min-h-9 items-center gap-2 text-sm"
                            >
                                <input
                                    type="checkbox"
                                    :checked="visibleColumns.includes(column.key)"
                                    :aria-label="
                                        t('Show ', 'Mostrar ') + localizedText(column.label) + t(' column', ' columna')
                                    "
                                    class="size-4 accent-primary"
                                    @change="toggleColumn(column.key)"
                                />
                                {{ localizedText(column.label) }}
                            </label>
                        </fieldset>
                    </div>

                    <Button variant="outline" size="sm" @click="addSection">
                        <PlusIcon data-icon="inline-start" aria-hidden="true" />
                        {{ t('Add Section', 'Añadir sección') }}
                    </Button>
                </div>
            </div>
        </CardHeader>

        <CardContent class="min-w-0 gap-0 px-0 pb-0">
            <div
                tabindex="0"
                role="region"
                :aria-label="localizedText('Document sections table. Scroll horizontally to view all columns.')"
                class="max-w-full overflow-x-auto outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
            >
                <table class="w-full min-w-[820px] border-collapse text-sm">
                    <caption class="sr-only">
                        {{ localizedText('Document sections, their status, targets, limits, and reviewers') }}
                    </caption>
                    <thead class="bg-muted/40 text-left text-xs text-muted-foreground">
                        <tr class="border-y border-border">
                            <th scope="col" class="w-10 px-4 py-2.5">
                                <input
                                    type="checkbox"
                                    :aria-label="
                                        t('Select all rows on this page', 'Seleccionar todas las filas de esta página')
                                    "
                                    :checked="allPageRowsSelected"
                                    :indeterminate="somePageRowsSelected"
                                    class="size-4 accent-primary"
                                    @change="togglePageRows"
                                />
                            </th>
                            <th scope="col" class="w-8 px-1 py-2.5">
                                <span class="sr-only">{{ t('Reorder', 'Reordenar') }}</span>
                            </th>
                            <th
                                v-if="visibleColumns.includes('header')"
                                scope="col"
                                class="min-w-64 px-3 py-2.5 font-medium"
                            >
                                {{ localizedText('Header') }}
                            </th>
                            <th
                                v-if="visibleColumns.includes('sectionType')"
                                scope="col"
                                class="min-w-40 px-3 py-2.5 font-medium"
                            >
                                {{ localizedText('Section Type') }}
                            </th>
                            <th
                                v-if="visibleColumns.includes('status')"
                                scope="col"
                                class="min-w-32 px-3 py-2.5 font-medium"
                            >
                                {{ localizedText('Status') }}
                            </th>
                            <th
                                v-if="visibleColumns.includes('target')"
                                scope="col"
                                class="w-24 px-3 py-2.5 text-right font-medium"
                            >
                                {{ localizedText('Target') }}
                            </th>
                            <th
                                v-if="visibleColumns.includes('limit')"
                                scope="col"
                                class="w-24 px-3 py-2.5 text-right font-medium"
                            >
                                {{ localizedText('Limit') }}
                            </th>
                            <th
                                v-if="visibleColumns.includes('reviewer')"
                                scope="col"
                                class="min-w-48 px-3 py-2.5 font-medium"
                            >
                                {{ localizedText('Reviewer') }}
                            </th>
                            <th scope="col" class="w-12 px-3 py-2.5">
                                <span class="sr-only">{{ t('Actions', 'Acciones') }}</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="row in pageRows"
                            :key="row.id"
                            class="border-b border-border/70 last:border-0 hover:bg-muted/30"
                        >
                            <td class="px-4 py-2.5">
                                <input
                                    type="checkbox"
                                    :checked="selectedIds.includes(row.id)"
                                    :aria-label="t('Select ', 'Seleccionar ') + localizedText(row.header)"
                                    class="size-4 accent-primary"
                                    @change="toggleRow(row.id)"
                                />
                            </td>
                            <td class="px-1 py-2.5 text-muted-foreground">
                                <GripVerticalIcon class="size-4" aria-hidden="true" />
                            </td>
                            <th
                                v-if="visibleColumns.includes('header')"
                                scope="row"
                                class="max-w-72 px-3 py-2.5 text-left font-medium"
                            >
                                <span class="block truncate">{{ localizedText(row.header) }}</span>
                            </th>
                            <td v-if="visibleColumns.includes('sectionType')" class="px-3 py-2.5 text-muted-foreground">
                                {{ localizedText(row.sectionType) }}
                            </td>
                            <td v-if="visibleColumns.includes('status')" class="px-3 py-2.5">
                                <span
                                    class="inline-flex min-h-6 items-center gap-1.5 rounded-md border px-2 text-xs"
                                    :class="
                                        cn(
                                            row.status === 'Done' &&
                                                'border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300',
                                            row.status !== 'Done' && 'border-border bg-muted/50 text-muted-foreground',
                                        )
                                    "
                                >
                                    <span
                                        class="size-1.5 rounded-full"
                                        :class="
                                            cn(
                                                row.status === 'Done' && 'bg-emerald-600 dark:bg-emerald-400',
                                                row.status !== 'Done' && 'bg-muted-foreground',
                                            )
                                        "
                                    ></span>
                                    {{ localizedText(row.status) }}
                                </span>
                            </td>
                            <td v-if="visibleColumns.includes('target')" class="px-3 py-2.5 text-right tabular-nums">
                                {{ row.target }}
                            </td>
                            <td v-if="visibleColumns.includes('limit')" class="px-3 py-2.5 text-right tabular-nums">
                                {{ row.limit }}
                            </td>
                            <td v-if="visibleColumns.includes('reviewer')" class="px-3 py-2.5">
                                <select
                                    v-model="row.reviewer"
                                    :aria-label="t('Reviewer for ', 'Revisor de ') + localizedText(row.header)"
                                    class="h-8 max-w-44 rounded-md border border-transparent bg-transparent px-2 text-sm outline-none hover:border-input focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring"
                                >
                                    <option v-for="reviewer in reviewers" :key="reviewer" :value="reviewer">
                                        {{ localizedText(reviewer) }}
                                    </option>
                                </select>
                            </td>
                            <td class="relative px-3 py-2.5" @focusout="closeActionsWhenFocusLeaves">
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    :aria-label="
                                        t('Open actions for ', 'Abrir acciones para ') + localizedText(row.header)
                                    "
                                    :aria-expanded="openRowActions === row.id"
                                    @click="openRowActions = openRowActions === row.id ? null : row.id"
                                >
                                    <EllipsisIcon aria-hidden="true" />
                                </Button>
                                <div
                                    v-if="openRowActions === row.id"
                                    role="group"
                                    :aria-label="t('Actions for ', 'Acciones para ') + localizedText(row.header)"
                                    class="absolute right-8 top-1 z-10 grid w-40 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-lg"
                                >
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        class="justify-start"
                                        @click="duplicateSection(row)"
                                        >{{ t('Duplicate section', 'Duplicar sección') }}</Button
                                    >
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        class="justify-start text-brand-destructive-text"
                                        @click="removeSection(row.id)"
                                        >{{ t('Remove section', 'Eliminar sección') }}</Button
                                    >
                                </div>
                            </td>
                        </tr>
                        <tr v-if="pageRows.length === 0">
                            <td :colspan="columnSpan" class="px-4 py-12 text-center text-sm text-muted-foreground">
                                {{ t('No document sections found.', 'No se encontraron secciones del documento.') }}
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <div class="flex flex-col gap-3 px-4 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6">
                <p class="text-sm text-muted-foreground" aria-live="polite">{{ selectionSummary }}</p>

                <div class="flex flex-wrap items-center justify-between gap-4 sm:justify-end">
                    <label class="flex items-center gap-2 text-sm text-muted-foreground">
                        {{ t('Rows per page', 'Filas por página') }}
                        <select
                            v-model.number="pageSize"
                            class="h-8 rounded-md border border-input bg-background px-2 text-foreground"
                        >
                            <option :value="10">10</option>
                            <option :value="20">20</option>
                            <option :value="30">30</option>
                        </select>
                    </label>

                    <span class="text-sm text-muted-foreground"
                        >{{ t('Page ', 'Página ') }}{{ page }}{{ t(' of ', ' de ') }}{{ pageCount }}</span
                    >

                    <div class="flex items-center gap-1">
                        <Button
                            variant="outline"
                            size="icon"
                            :aria-label="t('Go to first page', 'Ir a la primera página')"
                            :disabled="page === 1"
                            @click="page = 1"
                        >
                            <ChevronFirstIcon aria-hidden="true" />
                        </Button>
                        <Button
                            variant="outline"
                            size="icon"
                            :aria-label="t('Go to previous page', 'Ir a la página anterior')"
                            :disabled="page === 1"
                            @click="page--"
                        >
                            <ChevronLeftIcon aria-hidden="true" />
                        </Button>
                        <Button
                            variant="outline"
                            size="icon"
                            :aria-label="t('Go to next page', 'Ir a la página siguiente')"
                            :disabled="page === pageCount"
                            @click="page++"
                        >
                            <ChevronRightIcon aria-hidden="true" />
                        </Button>
                        <Button
                            variant="outline"
                            size="icon"
                            :aria-label="t('Go to last page', 'Ir a la última página')"
                            :disabled="page === pageCount"
                            @click="page = pageCount"
                        >
                            <ChevronLastIcon aria-hidden="true" />
                        </Button>
                    </div>
                </div>
            </div>
        </CardContent>
    </Card>
</template>
