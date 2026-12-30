<script lang="ts" setup>
import { ref, toRefs } from 'vue';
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
import { type Recommendation, useNewsletterWorkspace } from './workspace';

const { t: tr } = useI18n();
const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { recommendations } = toRefs(workspace.props);
const recommendationDialog = ref(false);
const pendingDelete = ref<Recommendation | null>(null);

function confirmDeleteRecommendation() {
    const recommendation = pendingDelete.value;
    if (!recommendation || busy.value) return;
    postAction(path + '/recommendations/' + recommendation.id + '/delete', 'recommendations', {
        onFinish: () => {
            pendingDelete.value = null;
        },
    });
}
</script>

<template>
    <header class="flex flex-wrap items-center justify-between gap-3">
        <div>
            <h2 class="text-lg font-semibold">
                {{ t('Recommended newsletters', 'Boletines recomendados') }}
            </h2>
            <p class="text-sm text-muted-foreground">
                {{
                    t(
                        'Add HTTPS links that appear on this publication’s archive.',
                        'Añade enlaces HTTPS que aparecerán en el archivo de esta publicación.',
                    )
                }}
            </p>
        </div>
        <Button v-if="isOwner" type="button" @click="recommendationDialog = true"
            >{{ t('Add recommendation', 'Añadir recomendación') }}
        </Button>
    </header>
    <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{
            t(
                'Only workspace owners can manage recommendations.',
                'Solo los propietarios del espacio pueden gestionar recomendaciones.',
            )
        }}
    </p>
    <Empty v-else-if="!recommendations.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('No recommendations yet', 'Todavía no hay recomendaciones') }}</EmptyTitle>
            <EmptyDescription
                >{{
                    t(
                        'Add an HTTPS newsletter link for your readers.',
                        'Añade un enlace HTTPS a un boletín para tus lectores.',
                    )
                }}
            </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article v-for="recommendation in recommendations" :key="recommendation.id">
            <Card class="h-full">
                <CardHeader>
                    <CardTitle>{{ recommendation.name }}</CardTitle>
                    <CardDescription>{{ recommendation.description }}</CardDescription>
                </CardHeader>
                <CardContent>
                    <a
                        :href="recommendation.url"
                        class="break-all text-brand-red-text underline"
                        rel="noopener noreferrer"
                        target="_blank"
                    >
                        {{ recommendation.url }}
                    </a>
                </CardContent>
                <CardFooter v-if="isOwner">
                    <Button
                        :disabled="busy"
                        size="sm"
                        type="button"
                        variant="outline"
                        @click="pendingDelete = recommendation"
                    >
                        {{ t('Remove recommendation', 'Quitar recomendación') }}
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <Dialog v-model:open="recommendationDialog">
        <DialogContent>
            <DialogHeader>
                <DialogTitle id="recommendation-dialog-title"
                    >{{ t('Add recommendation', 'Añadir recomendación') }}
                </DialogTitle>
                <DialogDescription
                    >{{ t('Only HTTPS newsletter links are accepted.', 'Solo se aceptan enlaces HTTPS a boletines.') }}
                </DialogDescription>
            </DialogHeader>
            <Form
                v-slot="{ errors, processing }"
                :action="mutationUrl(path + '/recommendations', 'recommendations')"
                aria-labelledby="recommendation-dialog-title"
                class="grid gap-4"
                method="post"
                @success="recommendationDialog = false"
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="recommendation-name-label"
                        :text="t('Newsletter name', 'Nombre del boletín')"
                        for="recommendation-name"
                    />
                    <Input
                        id="recommendation-name"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                        aria-labelledby="recommendation-name-label"
                        maxlength="120"
                        name="name"
                        required
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.url ? 'true' : undefined">
                    <FieldLabel
                        id="recommendation-url-label"
                        :text="t('HTTPS URL', 'URL HTTPS')"
                        for="recommendation-url"
                    />
                    <Input
                        id="recommendation-url"
                        :aria-invalid="Boolean(errors.url)"
                        :disabled="processing"
                        aria-labelledby="recommendation-url-label"
                        maxlength="2048"
                        name="url"
                        pattern="https://.*"
                        required
                        type="url"
                    />
                    <FieldError v-if="errors.url" :errors="[errors.url]" />
                </Field>
                <Field :data-invalid="errors.description ? 'true' : undefined">
                    <FieldLabel
                        id="recommendation-description-label"
                        :text="t('Description', 'Descripción')"
                        for="recommendation-description"
                    />
                    <Textarea
                        id="recommendation-description"
                        :aria-invalid="Boolean(errors.description)"
                        :disabled="processing"
                        aria-labelledby="recommendation-description-label"
                        maxlength="500"
                        name="description"
                        rows="3"
                    />
                    <FieldError v-if="errors.description" :errors="[errors.description]" />
                </Field>
                <p v-if="errors.newsletter" class="text-sm text-destructive" role="alert">
                    {{ errors.newsletter }}
                </p>
                <Button :disabled="processing" type="submit"
                    >{{ t('Save recommendation', 'Guardar recomendación') }}
                </Button>
            </Form>
        </DialogContent>
    </Dialog>
    <ConfirmActionDialog
        :busy="busy"
        :confirm-label="tr('common.confirm.newsletters.deleteRecommendationConfirm')"
        :description="tr('common.confirm.newsletters.deleteRecommendationDescription')"
        :open="Boolean(pendingDelete)"
        :title="
            pendingDelete
                ? tr('common.confirm.newsletters.deleteRecommendationTitle', { name: pendingDelete.name })
                : ''
        "
        confirm-variant="destructive"
        @cancel="pendingDelete = null"
        @confirm="confirmDeleteRecommendation"
        @update:open="(value) => !value && (pendingDelete = null)"
    />
</template>
