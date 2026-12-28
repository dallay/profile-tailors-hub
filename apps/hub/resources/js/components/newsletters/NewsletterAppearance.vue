<script lang="ts" setup>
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
                <CardTitle id="publication-appearance-title" as="h2"
                    >{{ t('Publication appearance', 'Apariencia de la publicación') }}
                </CardTitle>
                <CardDescription
                    >{{
                        t(
                            'These details appear at the top of the public archive.',
                            'Estos datos aparecen al inicio del archivo público.',
                        )
                    }}
                </CardDescription>
            </CardHeader>
            <CardContent>
                <Form
                    v-slot="{ errors, processing }"
                    :action="mutationUrl(path + `/publications/${activePublication.id}/appearance`, 'appearance')"
                    aria-labelledby="publication-appearance-title"
                    class="grid gap-4"
                    method="post"
                    @start="appearanceSaved = false"
                    @success="appearanceSaved = true"
                >
                    <input :value="appearancePublicEnabled ? 'true' : 'false'" name="public_enabled" type="hidden" />
                    <Field :data-invalid="errors.name ? 'true' : undefined">
                        <FieldLabel
                            id="appearance-name-label"
                            :text="t('Publication name', 'Nombre de la publicación')"
                            for="appearance-name"
                        />
                        <Input
                            id="appearance-name"
                            v-model="appearanceName"
                            :aria-invalid="Boolean(errors.name)"
                            :disabled="processing || !isOwner"
                            aria-labelledby="appearance-name-label"
                            maxlength="120"
                            name="name"
                            required
                        />
                        <FieldError v-if="errors.name" :errors="[errors.name]" />
                    </Field>
                    <Field :data-invalid="errors.description ? 'true' : undefined">
                        <FieldLabel
                            id="appearance-description-label"
                            :text="t('Description', 'Descripción')"
                            for="appearance-description"
                        />
                        <Textarea
                            id="appearance-description"
                            v-model="appearanceDescription"
                            :aria-invalid="Boolean(errors.description)"
                            :disabled="processing || !isOwner"
                            aria-labelledby="appearance-description-label"
                            maxlength="500"
                            name="description"
                            rows="3"
                        />
                        <FieldError v-if="errors.description" :errors="[errors.description]" />
                    </Field>
                    <Field :data-invalid="errors.accent_color ? 'true' : undefined">
                        <div class="grid gap-3 sm:grid-cols-2">
                            <Field>
                                <FieldLabel
                                    id="appearance-accent-picker-label"
                                    :text="t('Accent color picker', 'Selector de color de acento')"
                                    for="appearance-accent-picker"
                                />
                                <Input
                                    id="appearance-accent-picker"
                                    v-model="appearanceAccentColor"
                                    :aria-describedby="
                                        errors.accent_color ? 'appearance-accent-error' : 'appearance-accent-help'
                                    "
                                    :disabled="processing || !isOwner"
                                    aria-labelledby="appearance-accent-picker-label"
                                    class="h-12 w-16 p-1"
                                    type="color"
                                />
                            </Field>
                            <Field>
                                <FieldLabel
                                    id="appearance-accent-color-label"
                                    :text="t('Accent color hex', 'Color de acento hexadecimal')"
                                    for="appearance-accent-color"
                                />
                                <Input
                                    id="appearance-accent-color"
                                    v-model="appearanceAccentColor"
                                    :aria-describedby="
                                        errors.accent_color ? 'appearance-accent-error' : 'appearance-accent-help'
                                    "
                                    :aria-invalid="Boolean(errors.accent_color)"
                                    :disabled="processing || !isOwner"
                                    aria-labelledby="appearance-accent-color-label"
                                    maxlength="7"
                                    name="accent_color"
                                    pattern="^#[0-9A-Fa-f]{6}$"
                                    required
                                    type="text"
                                />
                            </Field>
                        </div>
                        <FieldDescription id="appearance-accent-help"
                            >{{
                                t(
                                    'Use a six-digit hex value. The accent is decorative; text keeps accessible theme colors.',
                                    'Usa un valor hexadecimal de seis dígitos. El acento es decorativo; el texto conserva los colores accesibles del tema.',
                                )
                            }}
                        </FieldDescription>
                        <FieldError
                            v-if="errors.accent_color"
                            id="appearance-accent-error"
                            :errors="[errors.accent_color]"
                        />
                    </Field>
                    <Field :data-invalid="errors.language ? 'true' : undefined">
                        <FieldLabel
                            id="appearance-language-label"
                            :text="t('Language of the issues', 'Idioma de las ediciones')"
                            for="appearance-language"
                        />
                        <NativeSelect
                            id="appearance-language"
                            v-model="appearanceLanguage"
                            :aria-describedby="
                                errors.language ? 'appearance-language-error' : 'appearance-language-help'
                            "
                            :aria-invalid="Boolean(errors.language)"
                            :disabled="processing || !isOwner"
                            name="language"
                        >
                            <NativeSelectOption value="">{{ t('Not set', 'Sin definir') }}</NativeSelectOption>
                            <NativeSelectOption value="en">English</NativeSelectOption>
                            <NativeSelectOption value="es">Español</NativeSelectOption>
                        </NativeSelect>
                        <FieldDescription id="appearance-language-help"
                            >{{
                                t(
                                    'Email apps and screen readers use it to read the issues aloud correctly. It does not translate anything.',
                                    'Las aplicaciones de correo y los lectores de pantalla lo usan para leer bien las ediciones en voz alta. No traduce nada.',
                                )
                            }}
                        </FieldDescription>
                        <FieldError v-if="errors.language" id="appearance-language-error" :errors="[errors.language]" />
                    </Field>
                    <Field orientation="horizontal">
                        <Switch
                            id="appearance-public-enabled"
                            v-model="appearancePublicEnabled"
                            :disabled="processing || !isOwner"
                            aria-describedby="appearance-public-help"
                        />
                        <FieldLabel :text="t('Publish archive', 'Publicar archivo')" for="appearance-public-enabled" />
                        <FieldDescription id="appearance-public-help"
                            >{{
                                t(
                                    'Disabled archives return not found.',
                                    'Los archivos desactivados devuelven no encontrado.',
                                )
                            }}
                        </FieldDescription>
                    </Field>
                    <Button v-if="isOwner" :disabled="processing" type="submit"
                        >{{ t('Save appearance', 'Guardar apariencia') }}
                    </Button>
                    <output v-if="appearanceSaved" class="text-sm text-muted-foreground"
                        >{{ t('Appearance saved.', 'Apariencia guardada.') }}
                    </output>
                </Form>
            </CardContent>
        </Card>
    </article>
</template>
