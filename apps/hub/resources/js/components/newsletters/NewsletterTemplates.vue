<script setup lang="ts">
import { computed, ref, toRefs } from 'vue';
import { Form } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { t } from '@/lib/locale';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import { useNewsletterWorkspace, type Template } from './workspace';

const workspace = useNewsletterWorkspace();
const { campaignForm, campaignHasUnsavedChanges, editCampaign, busy, isOwner, path, mutationUrl, postAction, setTab } =
    workspace;
const { templates } = toRefs(workspace.props);
const templateDialog = ref(false);
const templateBody = ref('');
const templateBodyError = computed(() =>
    templateBody.value && !isCampaignBodyWithinByteLimit(templateBody.value)
        ? t('Content must be 100,000 UTF-8 bytes or less.', 'El contenido no puede superar 100.000 bytes UTF-8.')
        : undefined,
);

// A template always starts a new draft, so it never saves over the draft being edited.
function useTemplate(template: Template) {
    if (
        busy.value ||
        (campaignHasUnsavedChanges.value &&
            !window.confirm(
                t(
                    'Discard your unsaved draft changes and start a new draft from this template?',
                    '¿Descartar los cambios sin guardar del borrador y empezar uno nuevo con esta plantilla?',
                ),
            ))
    )
        return;
    editCampaign();
    campaignForm.subject = template.subject;
    campaignForm.body = template.body;
    setTab('drafts');
}

function deleteTemplate(id: string) {
    postAction(path + '/templates/' + id + '/delete', 'templates');
}
</script>

<template>
    <header class="flex flex-wrap items-center justify-between gap-3">
        <h2 class="text-lg font-semibold">{{ t('Saved templates', 'Plantillas guardadas') }}</h2>
        <Button type="button" @click="templateDialog = true">{{ t('New template', 'Nueva plantilla') }}</Button>
    </header>
    <Empty v-if="!templates.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('No templates yet', 'Todavía no hay plantillas') }}</EmptyTitle>
            <EmptyDescription>{{
                t(
                    'Save reusable subject and body content for this publication.',
                    'Guarda asuntos y contenido reutilizables para esta publicación.',
                )
            }}</EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article v-for="template in templates" :key="template.id">
            <Card class="h-full">
                <CardHeader>
                    <CardTitle>{{ template.name }}</CardTitle>
                    <CardDescription>{{ template.subject }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <p class="line-clamp-4 whitespace-pre-wrap text-sm text-muted-foreground">
                        {{ template.body }}
                    </p>
                </CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button type="button" size="sm" @click="useTemplate(template)">{{
                        t('Use template', 'Usar plantilla')
                    }}</Button>
                    <Button
                        v-if="isOwner"
                        type="button"
                        size="sm"
                        variant="outline"
                        :disabled="busy"
                        @click="deleteTemplate(template.id)"
                    >
                        {{ t('Delete', 'Eliminar') }}
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <Dialog v-model:open="templateDialog">
        <DialogContent>
            <DialogHeader>
                <DialogTitle>{{ t('New template', 'Nueva plantilla') }}</DialogTitle>
                <DialogDescription>{{
                    t(
                        'Templates can be used to start a new issue.',
                        'Las plantillas permiten iniciar una edición nueva.',
                    )
                }}</DialogDescription>
            </DialogHeader>
            <Form
                :action="mutationUrl(path + '/templates', 'templates')"
                method="post"
                class="grid gap-4"
                v-slot="{ errors, processing }"
                @success="
                    templateDialog = false;
                    templateBody = '';
                "
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="template-name-label"
                        for="template-name"
                        :text="t('Template name', 'Nombre de la plantilla')"
                    />
                    <Input
                        id="template-name"
                        aria-labelledby="template-name-label"
                        name="name"
                        required
                        maxlength="120"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.subject ? 'true' : undefined">
                    <FieldLabel id="template-subject-label" for="template-subject" :text="t('Subject', 'Asunto')" />
                    <Input
                        id="template-subject"
                        aria-labelledby="template-subject-label"
                        name="subject"
                        required
                        maxlength="200"
                        :aria-invalid="Boolean(errors.subject)"
                        :disabled="processing"
                    />
                    <FieldError v-if="errors.subject" :errors="[errors.subject]" />
                </Field>
                <Field :data-invalid="Boolean(errors.body) || Boolean(templateBodyError) ? 'true' : undefined">
                    <FieldLabel id="template-body-label" for="template-body" :text="t('Content', 'Contenido')" />
                    <Textarea
                        id="template-body"
                        aria-labelledby="template-body-label"
                        v-model="templateBody"
                        name="body"
                        required
                        rows="7"
                        :aria-invalid="Boolean(errors.body) || Boolean(templateBodyError)"
                        :disabled="processing"
                    />
                    <FieldError v-if="errors.body || templateBodyError" :errors="[errors.body ?? templateBodyError]" />
                </Field>
                <Button type="submit" :disabled="processing || Boolean(templateBodyError)">
                    {{ t('Save template', 'Guardar plantilla') }}
                </Button>
            </Form>
        </DialogContent>
    </Dialog>
</template>
