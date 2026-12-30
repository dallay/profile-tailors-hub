<script lang="ts" setup>
import { ref, toRefs } from 'vue';
import { useI18n } from 'vue-i18n';
import { Form, Link } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { t } from '@/lib/locale';
import { type Segment, useNewsletterWorkspace } from './workspace';

const { t: tr } = useI18n();
const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { segments, activePublication } = toRefs(workspace.props);
const segmentDialog = ref(false);
const segmentStatus = ref('subscribed');
const segmentConsentSource = ref('');
const pendingDelete = ref<Segment | null>(null);

function segmentHref(segment: Segment) {
    return `${path}?publicationId=${activePublication.value.id}&segmentId=${segment.id}&tab=subscribers`;
}

function segmentDescription(segment: Segment) {
    const status = segment.status
        ? segment.status === 'subscribed'
            ? t('Subscribed', 'Suscrito')
            : segment.status === 'pending'
              ? t('Pending', 'Pendiente')
              : t('Unsubscribed', 'Dado de baja')
        : t('Any status', 'Cualquier estado');
    const source = segment.consentSource || t('Any consent source', 'Cualquier fuente de consentimiento');
    return `${status} · ${source}`;
}

function confirmDeleteSegment() {
    const segment = pendingDelete.value;
    if (!segment || busy.value) return;
    postAction(path + '/segments/' + segment.id + '/delete', 'segments', {
        onFinish: () => {
            pendingDelete.value = null;
        },
    });
}
</script>

<template>
    <header class="flex flex-wrap items-center justify-between gap-3">
        <div>
            <h2 class="text-lg font-semibold">{{ t('Saved segments', 'Segmentos guardados') }}</h2>
            <p class="text-sm text-muted-foreground">
                {{
                    t(
                        'Segments use subscriber status and consent source.',
                        'Los segmentos usan el estado del suscriptor y la fuente de consentimiento.',
                    )
                }}
            </p>
        </div>
        <Button v-if="isOwner" type="button" @click="segmentDialog = true"
            >{{ t('New segment', 'Nuevo segmento') }}
        </Button>
    </header>
    <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{
            t(
                'Only workspace owners can manage saved segments.',
                'Solo los propietarios del espacio pueden administrar segmentos guardados.',
            )
        }}
    </p>
    <Empty v-else-if="!segments.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('No saved segments yet', 'Todavía no hay segmentos') }}</EmptyTitle>
            <EmptyDescription
                >{{
                    t(
                        'Save a status or consent-source filter for this publication.',
                        'Guarda un filtro de estado o fuente de consentimiento para esta publicación.',
                    )
                }}
            </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article v-for="segment in segments" :key="segment.id">
            <Card class="h-full">
                <CardHeader>
                    <CardTitle>{{ segment.name }}</CardTitle>
                    <CardDescription>{{ segmentDescription(segment) }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <p class="text-2xl font-semibold tabular-nums">{{ segment.subscriberCount }}</p>
                    <p class="text-sm text-muted-foreground">
                        {{ t('Matching subscribers', 'Suscriptores coincidentes') }}
                    </p>
                </CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button as-child size="sm" variant="outline">
                        <Link :href="segmentHref(segment)">{{ t('View subscribers', 'Ver suscriptores') }}</Link>
                    </Button>
                    <Button :disabled="busy" size="sm" type="button" variant="ghost" @click="pendingDelete = segment">
                        {{ t('Delete', 'Eliminar') }}
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <Dialog v-model:open="segmentDialog">
        <DialogContent>
            <DialogHeader>
                <DialogTitle>{{ t('New segment', 'Nuevo segmento') }}</DialogTitle>
                <DialogDescription
                    >{{
                        t(
                            'Filter by the consent fields already recorded for subscribers.',
                            'Filtra con los datos de consentimiento ya registrados.',
                        )
                    }}
                </DialogDescription>
            </DialogHeader>
            <Form
                v-slot="{ errors, processing }"
                :action="mutationUrl(path + '/segments', 'segments')"
                class="grid gap-4"
                method="post"
                @success="
                    segmentDialog = false;
                    segmentStatus = 'subscribed';
                    segmentConsentSource = '';
                "
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="segment-name-label"
                        :text="t('Segment name', 'Nombre del segmento')"
                        for="segment-name"
                    />
                    <Input
                        id="segment-name"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                        aria-labelledby="segment-name-label"
                        maxlength="120"
                        name="name"
                        required
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.status ? 'true' : undefined">
                    <FieldLabel :text="t('Subscriber status', 'Estado del suscriptor')" for="segment-status" />
                    <NativeSelect
                        id="segment-status"
                        v-model="segmentStatus"
                        :aria-invalid="Boolean(errors.status)"
                        :disabled="processing"
                        :required="!segmentConsentSource.trim()"
                        name="status"
                    >
                        <option value="">{{ t('Any status', 'Cualquier estado') }}</option>
                        <option value="subscribed">{{ t('Subscribed', 'Suscrito') }}</option>
                        <option value="pending">
                            {{ t('Pending confirmation', 'Pendiente de confirmación') }}
                        </option>
                        <option value="unsubscribed">{{ t('Unsubscribed', 'Dado de baja') }}</option>
                    </NativeSelect>
                    <FieldError v-if="errors.status" :errors="[errors.status]" />
                </Field>
                <Field :data-invalid="errors.consent_source ? 'true' : undefined">
                    <FieldLabel
                        id="segment-consent-source-label"
                        :text="t('Consent source', 'Fuente de consentimiento')"
                        for="segment-consent-source"
                    />
                    <Input
                        id="segment-consent-source"
                        v-model="segmentConsentSource"
                        :aria-invalid="Boolean(errors.consent_source)"
                        :disabled="processing"
                        aria-labelledby="segment-consent-source-label"
                        maxlength="500"
                        name="consent_source"
                    />
                    <FieldError v-if="errors.consent_source" :errors="[errors.consent_source]" />
                </Field>
                <Button :disabled="processing" type="submit">{{ t('Save segment', 'Guardar segmento') }}</Button>
            </Form>
        </DialogContent>
    </Dialog>
    <ConfirmActionDialog
        :busy="busy"
        :confirm-label="tr('common.confirm.newsletters.deleteSegmentConfirm')"
        :description="tr('common.confirm.newsletters.deleteSegmentDescription')"
        :open="Boolean(pendingDelete)"
        :title="pendingDelete ? tr('common.confirm.newsletters.deleteSegmentTitle', { name: pendingDelete.name }) : ''"
        confirm-variant="destructive"
        @cancel="pendingDelete = null"
        @confirm="confirmDeleteSegment"
        @update:open="(value) => !value && (pendingDelete = null)"
    />
</template>
