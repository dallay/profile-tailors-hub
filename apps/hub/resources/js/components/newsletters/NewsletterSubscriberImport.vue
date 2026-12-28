<script setup lang="ts">
import { computed, onBeforeUnmount, ref, toRefs, watch } from 'vue';
import { router } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace, type SubscriberImportJob, type SubscriberImportPreview } from './workspace';

const workspace = useNewsletterWorkspace();
const { path } = workspace;
const { activePublication, csrfToken, subscriberImports } = toRefs(workspace.props);

const selectedFile = ref<File | null>(null);
const fileInput = ref<HTMLInputElement | null>(null);
const emailColumn = ref('');
const statusColumn = ref('');
const preview = ref<SubscriberImportPreview | null>(null);
const consentSource = ref('');
const confirmed = ref(false);
const previewing = ref(false);
const committing = ref(false);
const refreshing = ref(false);
const errorMessage = ref('');
const fieldErrors = ref<Record<string, string>>({});
const statusNotice = ref('');
const jobs = ref<SubscriberImportJob[]>([...subscriberImports.value]);
const expandedJobId = ref<string | null>(null);

let pollTimer: ReturnType<typeof setInterval> | undefined;

watch(
    () => subscriberImports.value,
    (next) => {
        jobs.value = [...next];
    },
);

watch(
    () => activePublication.value.id,
    () => {
        resetPreview();
        expandedJobId.value = null;
        jobs.value = [...subscriberImports.value];
    },
);

const hasActiveJob = computed(() => jobs.value.some((job) => job.status === 'queued' || job.status === 'running'));

watch(
    hasActiveJob,
    (active) => {
        if (active && !pollTimer) {
            pollTimer = setInterval(() => {
                void refreshJobs(true);
            }, 3000);
        } else if (!active && pollTimer) {
            clearInterval(pollTimer);
            pollTimer = undefined;
        }
    },
    { immediate: true },
);

onBeforeUnmount(() => {
    if (pollTimer) {
        clearInterval(pollTimer);
    }
});

function publicationQuery(extra?: Record<string, string>) {
    const params = new URLSearchParams({ publicationId: String(activePublication.value.id), ...extra });
    return params.toString();
}

function onFileChange(event: Event) {
    const target = event.currentTarget;
    if (!(target instanceof HTMLInputElement)) return;
    selectedFile.value = target.files?.[0] ?? null;
    emailColumn.value = '';
    statusColumn.value = '';
    preview.value = null;
    errorMessage.value = '';
    fieldErrors.value = {};
    statusNotice.value = '';
}

function resetPreview() {
    selectedFile.value = null;
    if (fileInput.value) {
        fileInput.value.value = '';
    }
    emailColumn.value = '';
    statusColumn.value = '';
    preview.value = null;
    consentSource.value = '';
    confirmed.value = false;
    errorMessage.value = '';
    fieldErrors.value = {};
    statusNotice.value = '';
}

function extractErrors(payload: unknown): { message: string; fields: Record<string, string> } {
    const fields: Record<string, string> = {};
    if (typeof payload === 'object' && payload !== null) {
        const record = payload as Record<string, unknown>;
        if (typeof record.errors === 'object' && record.errors !== null) {
            for (const [key, value] of Object.entries(record.errors as Record<string, unknown>)) {
                if (typeof value === 'string') {
                    fields[key] = value;
                } else if (Array.isArray(value) && typeof value[0] === 'string') {
                    fields[key] = value[0];
                }
            }
        }
        if (typeof record.message === 'string' && record.message.trim()) {
            return { message: record.message, fields };
        }
    }
    return {
        message: t(
            'Could not process the CSV request. Check the fields and try again.',
            'No se pudo procesar la solicitud CSV. Revisa los campos e inténtalo de nuevo.',
        ),
        fields,
    };
}

async function runPreview() {
    if (!selectedFile.value || previewing.value) return;
    previewing.value = true;
    errorMessage.value = '';
    fieldErrors.value = {};
    statusNotice.value = '';

    try {
        const formData = new FormData();
        formData.append('file', selectedFile.value);
        if (emailColumn.value) {
            formData.append('email_column', emailColumn.value);
        }
        if (statusColumn.value) {
            formData.append('status_column', statusColumn.value);
        }

        const response = await fetch(`${path}/subscriber-imports/preview?${publicationQuery()}`, {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'X-CSRF-TOKEN': csrfToken.value,
            },
            body: formData,
        });

        const payload = (await response.json().catch(() => null)) as
            | SubscriberImportPreview
            | Record<string, unknown>
            | null;
        if (!response.ok || !payload || !('previewToken' in payload)) {
            const parsed = extractErrors(payload);
            errorMessage.value = parsed.message;
            fieldErrors.value = parsed.fields;
            return;
        }

        const previewData = payload as SubscriberImportPreview;
        preview.value = previewData;
        emailColumn.value = previewData.emailColumn;
        statusColumn.value = previewData.statusColumn ?? '__none__';
    } catch {
        errorMessage.value = t(
            'Network error while previewing the CSV file.',
            'Error de red al previsualizar el archivo CSV.',
        );
    } finally {
        previewing.value = false;
    }
}

async function commitImport() {
    if (!preview.value || committing.value) return;
    committing.value = true;
    errorMessage.value = '';
    fieldErrors.value = {};
    statusNotice.value = '';

    try {
        const response = await fetch(`${path}/subscriber-imports?${publicationQuery()}`, {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-CSRF-TOKEN': csrfToken.value,
            },
            body: JSON.stringify({
                preview_token: preview.value.previewToken,
                consent_source: consentSource.value,
                confirmed: confirmed.value,
            }),
        });

        const payload = (await response.json().catch(() => null)) as
            | SubscriberImportJob
            | Record<string, unknown>
            | null;
        if (!response.ok || !payload || !('id' in payload)) {
            const parsed = extractErrors(payload);
            errorMessage.value = parsed.message;
            fieldErrors.value = parsed.fields;
            return;
        }

        const job = payload as SubscriberImportJob;
        jobs.value = [job, ...jobs.value.filter((item) => item.id !== job.id)];
        resetPreview();
        statusNotice.value =
            job.status === 'completed'
                ? t('CSV import completed.', 'Importación CSV completada.')
                : t('CSV import queued in the background.', 'Importación CSV puesta en cola en segundo plano.');
        router.reload({ only: ['subscribers', 'subscriberImports'] });
    } catch {
        errorMessage.value = t(
            'Network error while starting the CSV import.',
            'Error de red al iniciar la importación CSV.',
        );
    } finally {
        committing.value = false;
    }
}

async function refreshJobs(reloadSubscribersOnComplete = false) {
    if (refreshing.value) return;
    refreshing.value = true;
    try {
        const wasActive = hasActiveJob.value;
        const response = await fetch(`${path}/subscriber-imports?${publicationQuery()}`, {
            headers: { Accept: 'application/json' },
        });
        if (!response.ok) return;
        const payload = (await response.json().catch(() => null)) as { imports?: SubscriberImportJob[] } | null;
        if (payload?.imports) {
            jobs.value = payload.imports;
            if (reloadSubscribersOnComplete && wasActive && !hasActiveJob.value) {
                router.reload({ only: ['subscribers', 'subscriberImports'] });
            }
        }
    } finally {
        refreshing.value = false;
    }
}

async function downloadErrors(job: SubscriberImportJob) {
    const response = await fetch(`${path}/subscriber-imports/${job.id}/errors?${publicationQuery()}`, {
        headers: { Accept: 'text/csv' },
    });
    if (!response.ok) return;
    const blob = await response.blob();
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `subscriber-import-errors-${job.id}.csv`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
}

function statusLabel(status: SubscriberImportJob['status']) {
    const labels: Record<SubscriberImportJob['status'], [string, string]> = {
        previewed: ['Previewed', 'Previsualizado'],
        queued: ['Queued', 'En cola'],
        running: ['Running', 'En curso'],
        completed: ['Completed', 'Completado'],
        failed: ['Failed', 'Fallido'],
        expired: ['Expired', 'Expirado'],
    };
    return t(...labels[status]);
}

function statusVariant(status: SubscriberImportJob['status']): 'default' | 'secondary' | 'destructive' | 'outline' {
    if (status === 'completed') return 'secondary';
    if (status === 'failed') return 'destructive';
    return 'outline';
}

function reasonLabel(reason: string) {
    const labels: Record<string, [string, string]> = {
        duplicate_in_file: ['Duplicate in file', 'Duplicado en archivo'],
        existing_subscriber: ['Existing subscriber', 'Suscriptor existente'],
        unsubscribed: ['Unsubscribed in publication', 'Dado de baja en la publicación'],
        globally_suppressed: ['Globally suppressed', 'Suprimido globalmente'],
        non_sendable_status: ['Non-sendable status', 'Estado no enviable'],
        invalid_email: ['Invalid email', 'Correo inválido'],
    };
    const match = labels[reason];
    return match ? t(...match) : reason;
}

function toggleErrors(jobId: string) {
    expandedJobId.value = expandedJobId.value === jobId ? null : jobId;
}
</script>

<template>
    <Card class="max-w-2xl">
        <CardHeader>
            <CardTitle>{{ t('Import subscribers from CSV', 'Importar suscriptores desde CSV') }}</CardTitle>
            <CardDescription>
                {{
                    t(
                        'Preview changes first, confirm batch consent, and import in the background. Unsubscribed and suppressed addresses are never reactivated, and zero emails are sent.',
                        'Previsualiza los cambios primero, confirma el consentimiento del lote e importa en segundo plano. Las direcciones dadas de baja o suprimidas nunca se reactivan y no se envía ningún correo.',
                    )
                }}
            </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-4">
            <output v-if="statusNotice" class="rounded-md border bg-muted/40 px-3 py-2 text-sm">
                {{ statusNotice }}
            </output>
            <p v-if="errorMessage" role="alert" class="text-sm text-brand-destructive-text">
                {{ errorMessage }}
            </p>

            <div class="grid gap-3">
                <div class="grid gap-1 text-sm">
                    <label for="csv-import-file" class="font-medium">
                        {{ t('CSV file (max 2 MB, 5,000 rows)', 'Archivo CSV (máx. 2 MB, 5,000 filas)') }}
                    </label>
                    <input
                        id="csv-import-file"
                        ref="fileInput"
                        type="file"
                        accept=".csv,text/csv"
                        :disabled="previewing || committing"
                        class="rounded-md border bg-background p-2 text-sm"
                        @change="onFileChange"
                    />
                    <p v-if="fieldErrors.file" role="alert" class="text-sm text-brand-destructive-text">
                        {{ fieldErrors.file }}
                    </p>
                </div>

                <div v-if="preview" class="grid gap-3 sm:grid-cols-2">
                    <div class="grid gap-1 text-sm">
                        <label for="csv-import-email-column" class="font-medium">
                            {{ t('Email column', 'Columna de correo') }}
                        </label>
                        <select
                            id="csv-import-email-column"
                            v-model="emailColumn"
                            :disabled="previewing || committing"
                            class="rounded-md border bg-background p-2 text-sm"
                        >
                            <option v-for="header in preview.headers" :key="header" :value="header">
                                {{ header }}
                            </option>
                        </select>
                        <p v-if="fieldErrors.email_column" role="alert" class="text-sm text-brand-destructive-text">
                            {{ fieldErrors.email_column }}
                        </p>
                    </div>
                    <div class="grid gap-1 text-sm">
                        <label for="csv-import-status-column" class="font-medium">
                            {{ t('Status column (optional)', 'Columna de estado (opcional)') }}
                        </label>
                        <select
                            id="csv-import-status-column"
                            v-model="statusColumn"
                            :disabled="previewing || committing"
                            class="rounded-md border bg-background p-2 text-sm"
                        >
                            <option value="__none__">{{ t('None', 'Ninguna') }}</option>
                            <option v-for="header in preview.headers" :key="header" :value="header">
                                {{ header }}
                            </option>
                        </select>
                        <p v-if="fieldErrors.status_column" role="alert" class="text-sm text-brand-destructive-text">
                            {{ fieldErrors.status_column }}
                        </p>
                    </div>
                </div>

                <div class="flex flex-wrap gap-2">
                    <Button
                        type="button"
                        variant="outline"
                        :disabled="!selectedFile || previewing || committing"
                        @click="runPreview"
                    >
                        {{
                            previewing
                                ? t('Analyzing CSV…', 'Analizando CSV…')
                                : preview
                                  ? t('Update dry-run preview', 'Actualizar vista previa')
                                  : t('Preview CSV', 'Previsualizar CSV')
                        }}
                    </Button>
                    <Button
                        v-if="preview"
                        type="button"
                        variant="ghost"
                        :disabled="previewing || committing"
                        @click="resetPreview"
                    >
                        {{ t('Cancel', 'Cancelar') }}
                    </Button>
                </div>
            </div>

            <div v-if="preview" class="grid gap-4 rounded-lg border p-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h3 class="font-semibold">
                        {{ t('Dry-run preview', 'Vista previa en seco') }} · {{ preview.fileName }}
                    </h3>
                    <span class="text-xs text-muted-foreground">
                        {{ t('No subscribers have been written yet.', 'Aún no se ha guardado ningún suscriptor.') }}
                    </span>
                </div>

                <dl class="grid grid-cols-2 gap-2 text-sm sm:grid-cols-4">
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Eligible', 'Elegibles') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.eligible }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Duplicate in file', 'Duplicados') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.duplicateInFile }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Existing', 'Existentes') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.existingSubscriber }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Unsubscribed', 'Dados de baja') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.unsubscribed }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Suppressed', 'Suprimidos') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.globallySuppressed }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Non-sendable', 'No enviables') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.nonSendableStatus }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Invalid email', 'Inválidos') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.invalidEmail }}</dd>
                    </div>
                    <div class="rounded-md border p-2">
                        <dt class="text-xs text-muted-foreground">{{ t('Total rows', 'Total filas') }}</dt>
                        <dd class="text-base font-semibold">{{ preview.counts.total }}</dd>
                    </div>
                </dl>

                <div v-if="preview.rowErrors.length" class="grid gap-1">
                    <p class="text-xs font-medium text-muted-foreground">
                        {{
                            t(
                                `Excluded or invalid rows (${preview.rowErrors.length})`,
                                `Filas excluidas o inválidas (${preview.rowErrors.length})`,
                            )
                        }}
                    </p>
                    <ul class="max-h-40 divide-y overflow-y-auto rounded-md border text-xs">
                        <li
                            v-for="(rowError, idx) in preview.rowErrors.slice(0, 50)"
                            :key="`${rowError.row}-${idx}`"
                            class="flex flex-wrap items-center justify-between gap-2 px-3 py-1.5"
                        >
                            <span class="break-all">
                                {{ t('Row', 'Fila') }} {{ rowError.row }}: {{ rowError.email || '—' }}
                            </span>
                            <span class="text-muted-foreground">{{ reasonLabel(rowError.reason) }}</span>
                        </li>
                    </ul>
                </div>

                <div class="grid gap-3 border-t pt-3">
                    <div class="grid gap-1 text-sm">
                        <label for="csv-import-consent-source" class="font-medium">
                            {{ t('Batch consent statement', 'Declaración de consentimiento del lote') }}
                        </label>
                        <input
                            id="csv-import-consent-source"
                            v-model="consentSource"
                            type="text"
                            maxlength="500"
                            :disabled="committing"
                            class="rounded-md border bg-background p-2 text-sm"
                            :placeholder="
                                t(
                                    'Describe how and when these subscribers gave permission (e.g. Ghost opt-in export)',
                                    'Describe cómo y cuándo dieron permiso estos suscriptores (p. ej. exportación opt-in de Ghost)',
                                )
                            "
                        />
                        <p v-if="fieldErrors.consent_source" role="alert" class="text-sm text-brand-destructive-text">
                            {{ fieldErrors.consent_source }}
                        </p>
                    </div>

                    <div class="flex items-start gap-2 text-sm">
                        <input
                            id="csv-import-confirmed"
                            v-model="confirmed"
                            type="checkbox"
                            :disabled="committing"
                            class="mt-1"
                        />
                        <label for="csv-import-confirmed">
                            {{
                                t(
                                    'I confirm I have permission to send newsletters to all eligible contacts in this batch. An "active" status in the CSV is not proof of consent on its own.',
                                    'Confirmo que tengo permiso para enviar boletines a todos los contactos elegibles de este lote. Un estado "active" en el CSV no es prueba de consentimiento por sí solo.',
                                )
                            }}
                        </label>
                    </div>
                    <p v-if="fieldErrors.confirmed" role="alert" class="text-sm text-brand-destructive-text">
                        {{ fieldErrors.confirmed }}
                    </p>
                    <p v-if="fieldErrors.preview_token" role="alert" class="text-sm text-brand-destructive-text">
                        {{ fieldErrors.preview_token }}
                    </p>

                    <Button type="button" class="w-fit" :disabled="committing" @click="commitImport">
                        {{
                            committing
                                ? t('Starting import…', 'Iniciando importación…')
                                : t('Confirm and start import', 'Confirmar e iniciar importación')
                        }}
                    </Button>
                </div>
            </div>

            <div class="grid gap-2 border-t pt-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h3 class="text-sm font-semibold">
                        {{ t('Recent CSV imports', 'Importaciones CSV recientes') }}
                    </h3>
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        :disabled="refreshing"
                        @click="refreshJobs(false)"
                    >
                        {{ refreshing ? t('Refreshing…', 'Actualizando…') : t('Refresh', 'Actualizar') }}
                    </Button>
                </div>

                <p v-if="!jobs.length" class="text-sm text-muted-foreground">
                    {{ t('No CSV imports yet.', 'Todavía no hay importaciones CSV.') }}
                </p>

                <div v-else class="divide-y rounded-lg border">
                    <div v-for="job in jobs" :key="job.id" class="grid gap-2 p-3 text-sm">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <div class="min-w-0">
                                <p class="break-all font-medium">{{ job.fileName }}</p>
                                <p class="text-xs text-muted-foreground">
                                    {{ job.counts.imported }} {{ t('imported', 'importados') }} ·
                                    {{ job.counts.processed }}/{{ job.counts.eligible }}
                                    {{ t('processed', 'procesados') }} ·
                                    {{ job.counts.duplicateInFile + job.counts.existingSubscriber }}
                                    {{ t('duplicates/existing', 'duplicados/existentes') }} ·
                                    {{ job.counts.unsubscribed + job.counts.globallySuppressed }}
                                    {{ t('unsubscribed/suppressed', 'bajas/suprimidos') }} ·
                                    {{ job.counts.nonSendableStatus + job.counts.invalidEmail }}
                                    {{ t('excluded/invalid', 'excluidos/inválidos') }}
                                </p>
                            </div>
                            <Badge :variant="statusVariant(job.status)">{{ statusLabel(job.status) }}</Badge>
                        </div>

                        <div v-if="job.rowErrors.length" class="flex flex-wrap gap-2">
                            <Button type="button" size="sm" variant="outline" @click="toggleErrors(job.id)">
                                {{
                                    expandedJobId === job.id
                                        ? t('Hide row errors', 'Ocultar errores por fila')
                                        : t(
                                              `View row errors (${job.rowErrors.length})`,
                                              `Ver errores por fila (${job.rowErrors.length})`,
                                          )
                                }}
                            </Button>
                            <Button type="button" size="sm" variant="outline" @click="downloadErrors(job)">
                                {{ t('Download errors CSV', 'Descargar CSV de errores') }}
                            </Button>
                        </div>

                        <ul
                            v-if="expandedJobId === job.id && job.rowErrors.length"
                            class="max-h-40 divide-y overflow-y-auto rounded-md border text-xs"
                        >
                            <li
                                v-for="(rowError, idx) in job.rowErrors.slice(0, 100)"
                                :key="`${job.id}-${rowError.row}-${idx}`"
                                class="flex flex-wrap items-center justify-between gap-2 px-3 py-1.5"
                            >
                                <span class="break-all">
                                    {{ t('Row', 'Fila') }} {{ rowError.row }}: {{ rowError.email || '—' }}
                                </span>
                                <span class="text-muted-foreground">{{ reasonLabel(rowError.reason) }}</span>
                            </li>
                        </ul>
                    </div>
                </div>
            </div>
        </CardContent>
    </Card>
</template>
