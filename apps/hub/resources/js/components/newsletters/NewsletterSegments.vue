<script setup lang="ts">
import { ref, toRefs } from 'vue';
import { Form, Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace, type Segment } from './workspace';

const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { segments, activePublication } = toRefs(workspace.props);
const segmentDialog = ref(false);
const segmentStatus = ref('subscribed');
const segmentConsentSource = ref('');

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

function deleteSegment(id: string) {
    postAction(path + '/segments/' + id + '/delete', 'segments');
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
        <Button v-if="isOwner" type="button" @click="segmentDialog = true">{{
            t('New segment', 'Nuevo segmento')
        }}</Button>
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
            <EmptyDescription>{{
                t(
                    'Save a status or consent-source filter for this publication.',
                    'Guarda un filtro de estado o fuente de consentimiento para esta publicación.',
                )
            }}</EmptyDescription>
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
                    <Button type="button" size="sm" variant="ghost" :disabled="busy" @click="deleteSegment(segment.id)">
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
                <DialogDescription>{{
                    t(
                        'Filter by the consent fields already recorded for subscribers.',
                        'Filtra con los datos de consentimiento ya registrados.',
                    )
                }}</DialogDescription>
            </DialogHeader>
            <Form
                :action="mutationUrl(path + '/segments', 'segments')"
                method="post"
                class="grid gap-4"
                v-slot="{ errors, processing }"
                @success="
                    segmentDialog = false;
                    segmentStatus = 'subscribed';
                    segmentConsentSource = '';
                "
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="segment-name-label"
                        for="segment-name"
                        :text="t('Segment name', 'Nombre del segmento')"
                    />
                    <Input
                        id="segment-name"
                        aria-labelledby="segment-name-label"
                        name="name"
                        required
                        maxlength="120"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.status ? 'true' : undefined">
                    <FieldLabel for="segment-status" :text="t('Subscriber status', 'Estado del suscriptor')" />
                    <NativeSelect
                        id="segment-status"
                        v-model="segmentStatus"
                        name="status"
                        :required="!segmentConsentSource.trim()"
                        :aria-invalid="Boolean(errors.status)"
                        :disabled="processing"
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
                        for="segment-consent-source"
                        :text="t('Consent source', 'Fuente de consentimiento')"
                    />
                    <Input
                        id="segment-consent-source"
                        aria-labelledby="segment-consent-source-label"
                        v-model="segmentConsentSource"
                        name="consent_source"
                        maxlength="500"
                        :aria-invalid="Boolean(errors.consent_source)"
                        :disabled="processing"
                    />
                    <FieldError v-if="errors.consent_source" :errors="[errors.consent_source]" />
                </Field>
                <Button type="submit" :disabled="processing">{{ t('Save segment', 'Guardar segmento') }}</Button>
            </Form>
        </DialogContent>
    </Dialog>
</template>
