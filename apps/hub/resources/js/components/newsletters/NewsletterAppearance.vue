<script setup lang="ts">
import { ref, toRefs, watch } from 'vue';
import { Form } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { isOwner, path, mutationUrl } = workspace;
const { activePublication } = toRefs(workspace.props);
const appearanceName = ref(activePublication.value.name);
const appearanceDescription = ref(activePublication.value.description);
const appearanceAccentColor = ref(activePublication.value.accentColor);
const appearancePublicEnabled = ref(activePublication.value.publicEnabled);
const appearanceLanguage = ref(activePublication.value.language ?? '');
const appearanceSaved = ref(false);

watch(activePublication, (publication) => {
    appearanceName.value = publication.name;
    appearanceDescription.value = publication.description;
    appearanceAccentColor.value = publication.accentColor;
    appearancePublicEnabled.value = publication.publicEnabled;
    appearanceLanguage.value = publication.language ?? '';
    appearanceSaved.value = false;
});
</script>

<template>
    <article class="max-w-2xl">
        <Card>
            <CardHeader>
                <CardTitle as="h2" id="publication-appearance-title">{{
                    t('Publication appearance', 'Apariencia de la publicación')
                }}</CardTitle>
                <CardDescription>{{
                    t(
                        'These details appear at the top of the public archive.',
                        'Estos datos aparecen al inicio del archivo público.',
                    )
                }}</CardDescription>
            </CardHeader>
            <CardContent>
                <Form
                    :action="mutationUrl(path + `/publications/${activePublication.id}/appearance`, 'appearance')"
                    method="post"
                    aria-labelledby="publication-appearance-title"
                    class="grid gap-4"
                    v-slot="{ errors, processing }"
                    @start="appearanceSaved = false"
                    @success="appearanceSaved = true"
                >
                    <input type="hidden" name="public_enabled" :value="appearancePublicEnabled ? 'true' : 'false'" />
                    <Field :data-invalid="errors.name ? 'true' : undefined">
                        <FieldLabel
                            id="appearance-name-label"
                            for="appearance-name"
                            :text="t('Publication name', 'Nombre de la publicación')"
                        />
                        <Input
                            id="appearance-name"
                            aria-labelledby="appearance-name-label"
                            v-model="appearanceName"
                            name="name"
                            required
                            maxlength="120"
                            :disabled="processing || !isOwner"
                            :aria-invalid="Boolean(errors.name)"
                        />
                        <FieldError v-if="errors.name" :errors="[errors.name]" />
                    </Field>
                    <Field :data-invalid="errors.description ? 'true' : undefined">
                        <FieldLabel
                            id="appearance-description-label"
                            for="appearance-description"
                            :text="t('Description', 'Descripción')"
                        />
                        <Textarea
                            id="appearance-description"
                            aria-labelledby="appearance-description-label"
                            v-model="appearanceDescription"
                            name="description"
                            rows="3"
                            maxlength="500"
                            :disabled="processing || !isOwner"
                            :aria-invalid="Boolean(errors.description)"
                        />
                        <FieldError v-if="errors.description" :errors="[errors.description]" />
                    </Field>
                    <Field :data-invalid="errors.accent_color ? 'true' : undefined">
                        <div class="grid gap-3 sm:grid-cols-2">
                            <Field>
                                <FieldLabel
                                    id="appearance-accent-picker-label"
                                    for="appearance-accent-picker"
                                    :text="t('Accent color picker', 'Selector de color de acento')"
                                />
                                <Input
                                    id="appearance-accent-picker"
                                    aria-labelledby="appearance-accent-picker-label"
                                    v-model="appearanceAccentColor"
                                    type="color"
                                    class="h-12 w-16 p-1"
                                    :disabled="processing || !isOwner"
                                    :aria-describedby="
                                        errors.accent_color ? 'appearance-accent-error' : 'appearance-accent-help'
                                    "
                                />
                            </Field>
                            <Field>
                                <FieldLabel
                                    id="appearance-accent-color-label"
                                    for="appearance-accent-color"
                                    :text="t('Accent color hex', 'Color de acento hexadecimal')"
                                />
                                <Input
                                    id="appearance-accent-color"
                                    aria-labelledby="appearance-accent-color-label"
                                    v-model="appearanceAccentColor"
                                    name="accent_color"
                                    type="text"
                                    required
                                    pattern="^#[0-9A-Fa-f]{6}$"
                                    maxlength="7"
                                    :disabled="processing || !isOwner"
                                    :aria-invalid="Boolean(errors.accent_color)"
                                    :aria-describedby="
                                        errors.accent_color ? 'appearance-accent-error' : 'appearance-accent-help'
                                    "
                                />
                            </Field>
                        </div>
                        <FieldDescription id="appearance-accent-help">{{
                            t(
                                'Use a six-digit hex value. The accent is decorative; text keeps accessible theme colors.',
                                'Usa un valor hexadecimal de seis dígitos. El acento es decorativo; el texto conserva los colores accesibles del tema.',
                            )
                        }}</FieldDescription>
                        <FieldError
                            v-if="errors.accent_color"
                            id="appearance-accent-error"
                            :errors="[errors.accent_color]"
                        />
                    </Field>
                    <Field :data-invalid="errors.language ? 'true' : undefined">
                        <FieldLabel
                            id="appearance-language-label"
                            for="appearance-language"
                            :text="t('Language of the issues', 'Idioma de las ediciones')"
                        />
                        <NativeSelect
                            id="appearance-language"
                            v-model="appearanceLanguage"
                            name="language"
                            :disabled="processing || !isOwner"
                            :aria-invalid="Boolean(errors.language)"
                            :aria-describedby="
                                errors.language ? 'appearance-language-error' : 'appearance-language-help'
                            "
                        >
                            <NativeSelectOption value="">{{ t('Not set', 'Sin definir') }}</NativeSelectOption>
                            <NativeSelectOption value="en">English</NativeSelectOption>
                            <NativeSelectOption value="es">Español</NativeSelectOption>
                        </NativeSelect>
                        <FieldDescription id="appearance-language-help">{{
                            t(
                                'Email apps and screen readers use it to read the issues aloud correctly. It does not translate anything.',
                                'Las aplicaciones de correo y los lectores de pantalla lo usan para leer bien las ediciones en voz alta. No traduce nada.',
                            )
                        }}</FieldDescription>
                        <FieldError v-if="errors.language" id="appearance-language-error" :errors="[errors.language]" />
                    </Field>
                    <Field orientation="horizontal">
                        <Switch
                            id="appearance-public-enabled"
                            v-model="appearancePublicEnabled"
                            :disabled="processing || !isOwner"
                            aria-describedby="appearance-public-help"
                        />
                        <FieldLabel for="appearance-public-enabled" :text="t('Publish archive', 'Publicar archivo')" />
                        <FieldDescription id="appearance-public-help">{{
                            t(
                                'Disabled archives return not found.',
                                'Los archivos desactivados devuelven no encontrado.',
                            )
                        }}</FieldDescription>
                    </Field>
                    <Button v-if="isOwner" type="submit" :disabled="processing">{{
                        t('Save appearance', 'Guardar apariencia')
                    }}</Button>
                    <output v-if="appearanceSaved" class="text-sm text-muted-foreground">{{
                        t('Appearance saved.', 'Apariencia guardada.')
                    }}</output>
                </Form>
            </CardContent>
        </Card>
    </article>
</template>
