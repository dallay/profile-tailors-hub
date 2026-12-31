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
            ? tr('newsletters.segments.status.subscribed')
            : segment.status === 'pending'
              ? tr('newsletters.segments.status.pending')
              : tr('newsletters.segments.status.unsubscribed')
        : tr('newsletters.segments.status.any');
    const source = segment.consentSource || tr('newsletters.segments.anyConsentSource');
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
            <h2 class="text-lg font-semibold">{{ tr('newsletters.segments.title') }}</h2>
            <p class="text-sm text-muted-foreground">
                {{ tr('newsletters.segments.description') }}
            </p>
        </div>
        <Button v-if="isOwner" type="button" @click="segmentDialog = true"
            >{{ tr('newsletters.segments.new') }}
        </Button>
    </header>
    <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{ tr('newsletters.segments.ownerOnly') }}
    </p>
    <Empty v-else-if="!segments.length">
        <EmptyHeader>
            <EmptyTitle>{{ tr('newsletters.segments.emptyTitle') }}</EmptyTitle>
            <EmptyDescription>{{ tr('newsletters.segments.emptyDescription') }} </EmptyDescription>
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
                        {{ tr('newsletters.segments.matchingSubscribers') }}
                    </p>
                </CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button as-child size="sm" variant="outline">
                        <Link :href="segmentHref(segment)">{{ tr('newsletters.segments.viewSubscribers') }}</Link>
                    </Button>
                    <Button :disabled="busy" size="sm" type="button" variant="ghost" @click="pendingDelete = segment">
                        {{ tr('newsletters.segments.delete') }}
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <Dialog v-model:open="segmentDialog">
        <DialogContent>
            <DialogHeader>
                <DialogTitle>{{ tr('newsletters.segments.new') }}</DialogTitle>
                <DialogDescription>{{ tr('newsletters.segments.formDescription') }} </DialogDescription>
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
                    <FieldLabel id="segment-name-label" :text="tr('newsletters.segments.name')" for="segment-name" />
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
                    <FieldLabel :text="tr('newsletters.segments.subscriberStatus')" for="segment-status" />
                    <NativeSelect
                        id="segment-status"
                        v-model="segmentStatus"
                        :aria-invalid="Boolean(errors.status)"
                        :disabled="processing"
                        :required="!segmentConsentSource.trim()"
                        name="status"
                    >
                        <option value="">{{ tr('newsletters.segments.status.any') }}</option>
                        <option value="subscribed">{{ tr('newsletters.segments.status.subscribed') }}</option>
                        <option value="pending">
                            {{ tr('newsletters.segments.status.pendingConfirmation') }}
                        </option>
                        <option value="unsubscribed">{{ tr('newsletters.segments.status.unsubscribed') }}</option>
                    </NativeSelect>
                    <FieldError v-if="errors.status" :errors="[errors.status]" />
                </Field>
                <Field :data-invalid="errors.consent_source ? 'true' : undefined">
                    <FieldLabel
                        id="segment-consent-source-label"
                        :text="tr('newsletters.segments.consentSource')"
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
                <Button :disabled="processing" type="submit">{{ tr('newsletters.segments.save') }}</Button>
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
