<script setup lang="ts">
import { ref, toRefs } from 'vue';
import { Form } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { recommendations } = toRefs(workspace.props);
const recommendationDialog = ref(false);

function deleteRecommendation(id: string) {
    postAction(path + '/recommendations/' + id + '/delete', 'recommendations');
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
        <Button v-if="isOwner" type="button" @click="recommendationDialog = true">{{
            t('Add recommendation', 'Añadir recomendación')
        }}</Button>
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
            <EmptyDescription>{{
                t(
                    'Add an HTTPS newsletter link for your readers.',
                    'Añade un enlace HTTPS a un boletín para tus lectores.',
                )
            }}</EmptyDescription>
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
                        target="_blank"
                        rel="noopener noreferrer"
                        class="break-all text-brand-red-text underline"
                    >
                        {{ recommendation.url }}
                    </a>
                </CardContent>
                <CardFooter v-if="isOwner">
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        :disabled="busy"
                        @click="deleteRecommendation(recommendation.id)"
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
                <DialogTitle id="recommendation-dialog-title">{{
                    t('Add recommendation', 'Añadir recomendación')
                }}</DialogTitle>
                <DialogDescription>{{
                    t('Only HTTPS newsletter links are accepted.', 'Solo se aceptan enlaces HTTPS a boletines.')
                }}</DialogDescription>
            </DialogHeader>
            <Form
                :action="mutationUrl(path + '/recommendations', 'recommendations')"
                method="post"
                aria-labelledby="recommendation-dialog-title"
                class="grid gap-4"
                v-slot="{ errors, processing }"
                @success="recommendationDialog = false"
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="recommendation-name-label"
                        for="recommendation-name"
                        :text="t('Newsletter name', 'Nombre del boletín')"
                    />
                    <Input
                        id="recommendation-name"
                        aria-labelledby="recommendation-name-label"
                        name="name"
                        required
                        maxlength="120"
                        :disabled="processing"
                        :aria-invalid="Boolean(errors.name)"
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.url ? 'true' : undefined">
                    <FieldLabel
                        id="recommendation-url-label"
                        for="recommendation-url"
                        :text="t('HTTPS URL', 'URL HTTPS')"
                    />
                    <Input
                        id="recommendation-url"
                        aria-labelledby="recommendation-url-label"
                        name="url"
                        type="url"
                        pattern="https://.*"
                        required
                        maxlength="2048"
                        :disabled="processing"
                        :aria-invalid="Boolean(errors.url)"
                    />
                    <FieldError v-if="errors.url" :errors="[errors.url]" />
                </Field>
                <Field :data-invalid="errors.description ? 'true' : undefined">
                    <FieldLabel
                        id="recommendation-description-label"
                        for="recommendation-description"
                        :text="t('Description', 'Descripción')"
                    />
                    <Textarea
                        id="recommendation-description"
                        aria-labelledby="recommendation-description-label"
                        name="description"
                        rows="3"
                        maxlength="500"
                        :disabled="processing"
                        :aria-invalid="Boolean(errors.description)"
                    />
                    <FieldError v-if="errors.description" :errors="[errors.description]" />
                </Field>
                <p v-if="errors.newsletter" role="alert" class="text-sm text-brand-destructive-text">
                    {{ errors.newsletter }}
                </p>
                <Button type="submit" :disabled="processing">{{
                    t('Save recommendation', 'Guardar recomendación')
                }}</Button>
            </Form>
        </DialogContent>
    </Dialog>
</template>
