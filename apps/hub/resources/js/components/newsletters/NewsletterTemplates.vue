<script lang="ts" setup>
import { computed, ref, toRefs } from 'vue';
import { useI18n } from 'vue-i18n';
import { Form } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { t } from '@/lib/locale';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import { type Template, useNewsletterWorkspace } from './workspace';

const { t: tr } = useI18n();
const workspace = useNewsletterWorkspace();
const {
    campaignForm,
    campaignHasUnsavedChanges,
    editCampaign,
    fetchTemplate,
    busy,
    isOwner,
    path,
    mutationUrl,
    postAction,
    setTab,
} = workspace;
const { templates } = toRefs(workspace.props);
const templateDialog = ref(false);
const templateBody = ref('');
const pendingAction = ref<{ kind: 'use' | 'delete'; template: Template } | null>(null);
const confirmDialog = computed(() => {
    if (!pendingAction.value) return null;
    if (pendingAction.value.kind === 'use') {
        return {
            title: tr('common.confirm.newsletters.useTemplateTitle'),
            description: tr('common.confirm.newsletters.useTemplateDescription', {
                name: pendingAction.value.template.name,
            }),
            confirmLabel: tr('common.confirm.newsletters.useTemplateConfirm'),
        };
    }
    return {
        title: tr('common.confirm.newsletters.deleteTemplateTitle', { name: pendingAction.value.template.name }),
        description: tr('common.confirm.newsletters.deleteTemplateDescription'),
        confirmLabel: tr('common.confirm.newsletters.deleteTemplateConfirm'),
    };
});
const templateBodyError = computed(() =>
    templateBody.value && !isCampaignBodyWithinByteLimit(templateBody.value)
        ? t('Content must be 100,000 UTF-8 bytes or less.', 'El contenido no puede superar 100.000 bytes UTF-8.')
        : undefined,
);

async function applyTemplate(template: Template) {
    if (busy.value) return;
    const loaded = await fetchTemplate(template.id);
    if (!loaded) return;
    editCampaign();
    campaignForm.subject = loaded.subject;
    campaignForm.body = loaded.body;
    setTab('drafts');
}

// A template always starts a new draft, so it never saves over the draft being edited.
function useTemplate(template: Template) {
    if (busy.value) return;
    if (campaignHasUnsavedChanges.value) {
        pendingAction.value = { kind: 'use', template };
        return;
    }
    void applyTemplate(template);
}

function requestDeleteTemplate(template: Template) {
    if (busy.value) return;
    pendingAction.value = { kind: 'delete', template };
}

function confirmPendingAction() {
    const action = pendingAction.value;
    if (!action || busy.value) return;
    if (action.kind === 'use') {
        pendingAction.value = null;
        void applyTemplate(action.template);
        return;
    }
    postAction(path + '/templates/' + action.template.id + '/delete', 'templates', {
        onFinish: () => {
            pendingAction.value = null;
        },
    });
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
            <EmptyDescription
                >{{
                    t(
                        'Save reusable subject and body content for this publication.',
                        'Guarda asuntos y contenido reutilizables para esta publicación.',
                    )
                }}
            </EmptyDescription>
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
                    <Button :disabled="busy" size="sm" type="button" @click="useTemplate(template)"
                        >{{ t('Use template', 'Usar plantilla') }}
                    </Button>
                    <Button
                        v-if="isOwner"
                        :disabled="busy"
                        size="sm"
                        type="button"
                        variant="outline"
                        @click="requestDeleteTemplate(template)"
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
                <DialogDescription
                    >{{
                        t(
                            'Templates can be used to start a new issue.',
                            'Las plantillas permiten iniciar una edición nueva.',
                        )
                    }}
                </DialogDescription>
            </DialogHeader>
            <Form
                v-slot="{ errors, processing }"
                :action="mutationUrl(path + '/templates', 'templates')"
                class="grid gap-4"
                method="post"
                @success="
                    templateDialog = false;
                    templateBody = '';
                "
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="template-name-label"
                        :text="t('Template name', 'Nombre de la plantilla')"
                        for="template-name"
                    />
                    <Input
                        id="template-name"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                        aria-labelledby="template-name-label"
                        maxlength="120"
                        name="name"
                        required
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.subject ? 'true' : undefined">
                    <FieldLabel id="template-subject-label" :text="t('Subject', 'Asunto')" for="template-subject" />
                    <Input
                        id="template-subject"
                        :aria-invalid="Boolean(errors.subject)"
                        :disabled="processing"
                        aria-labelledby="template-subject-label"
                        maxlength="200"
                        name="subject"
                        required
                    />
                    <FieldError v-if="errors.subject" :errors="[errors.subject]" />
                </Field>
                <Field :data-invalid="Boolean(errors.body) || Boolean(templateBodyError) ? 'true' : undefined">
                    <FieldLabel id="template-body-label" :text="t('Content', 'Contenido')" for="template-body" />
                    <Textarea
                        id="template-body"
                        v-model="templateBody"
                        :aria-invalid="Boolean(errors.body) || Boolean(templateBodyError)"
                        :disabled="processing"
                        aria-labelledby="template-body-label"
                        name="body"
                        required
                        rows="7"
                    />
                    <FieldError v-if="errors.body || templateBodyError" :errors="[errors.body ?? templateBodyError]" />
                </Field>
                <Button :disabled="processing || Boolean(templateBodyError)" type="submit">
                    {{ t('Save template', 'Guardar plantilla') }}
                </Button>
            </Form>
        </DialogContent>
    </Dialog>
    <ConfirmActionDialog
        :busy="busy"
        :confirm-label="confirmDialog?.confirmLabel"
        :description="confirmDialog?.description"
        :open="Boolean(pendingAction)"
        :title="confirmDialog?.title ?? ''"
        confirm-variant="destructive"
        @cancel="pendingAction = null"
        @confirm="confirmPendingAction"
        @update:open="(value) => !value && (pendingAction = null)"
    />
</template>
