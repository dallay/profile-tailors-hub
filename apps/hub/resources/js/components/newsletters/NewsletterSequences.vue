<script lang="ts" setup>
import { ref, toRefs } from 'vue';
import { Form, Link } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { t } from '@/lib/locale';
import { type Sequence, sequenceStatusLabel, useNewsletterWorkspace } from './workspace';

type SequenceStepForm = { kind: 'email' | 'wait'; template_id: string; delay_days: string };

const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, updateSequenceStatus } = workspace;
const { templates, sequences, activeSequence, sequenceSteps, activePublication } = toRefs(workspace.props);
const sequenceDialog = ref(false);
const sequenceName = ref('');
const sequenceStepsForm = ref<SequenceStepForm[]>([]);

function beginSequence() {
    sequenceName.value = '';
    sequenceStepsForm.value = templates.value.length
        ? [
              { kind: 'email', template_id: String(templates.value[0].id), delay_days: '0' },
              { kind: 'wait', template_id: '', delay_days: '3' },
          ]
        : [];
    sequenceDialog.value = true;
}

function addSequenceStep(kind: SequenceStepForm['kind']) {
    sequenceStepsForm.value.push({
        kind,
        template_id: kind === 'email' ? String(templates.value[0]?.id ?? '') : '',
        delay_days: kind === 'wait' ? '1' : '0',
    });
}

function removeSequenceStep(index: number) {
    sequenceStepsForm.value.splice(index, 1);
}

function sequenceUrl(sequence: Sequence) {
    return `${path}?publicationId=${activePublication.value.id}&tab=sequences&sequenceId=${sequence.id}`;
}
</script>

<template>
    <header class="flex flex-wrap items-center justify-between gap-3">
        <div>
            <h2 class="text-lg font-semibold">{{ t('Sequences', 'Secuencias') }}</h2>
            <p class="text-sm text-muted-foreground">
                {{
                    t(
                        'Use Email and Wait steps; conditional branches are not available.',
                        'Usa pasos de Email y Espera; no hay ramas condicionales.',
                    )
                }}
            </p>
        </div>
        <Button v-if="isOwner && templates.length" type="button" @click="beginSequence"
            >{{ t('New sequence', 'Nueva secuencia') }}
        </Button>
    </header>
    <p v-if="!templates.length" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{ t('Create a Template before building a Sequence.', 'Crea una plantilla antes de diseñar una secuencia.') }}
    </p>
    <Empty v-else-if="!sequences.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('No sequences yet', 'Todavía no hay secuencias') }}</EmptyTitle>
            <EmptyDescription
                >{{
                    t(
                        'Create a welcome sequence for newly confirmed subscribers.',
                        'Crea una secuencia de bienvenida para nuevos suscriptores confirmados.',
                    )
                }}
            </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article v-for="sequence in sequences" :key="sequence.id">
            <Card class="h-full">
                <CardHeader>
                    <CardTitle>{{ sequence.name }}</CardTitle>
                    <CardDescription
                        >{{ sequence.stepCount }} {{ t('Email/Wait steps', 'pasos de Email/Espera') }}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Badge :variant="sequence.status === 'active' ? 'secondary' : 'outline'"
                        >{{ sequenceStatusLabel(sequence.status) }}
                    </Badge>
                </CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button
                        v-if="isOwner"
                        :disabled="busy"
                        size="sm"
                        type="button"
                        @click="updateSequenceStatus(sequence, sequence.status === 'active' ? 'paused' : 'active')"
                    >
                        {{ sequence.status === 'active' ? t('Pause', 'Pausar') : t('Activate', 'Activar') }}
                    </Button>
                    <Button as-child size="sm" type="button" variant="outline">
                        <Link :href="sequenceUrl(sequence)">{{ t('Edit steps', 'Ver pasos') }}</Link>
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <Card v-if="activeSequence">
        <CardHeader>
            <CardTitle as="h2">{{ activeSequence.name }}</CardTitle>
            <CardDescription>{{ t('Email and Wait steps', 'Pasos de Email y Espera') }}</CardDescription>
        </CardHeader>
        <CardContent>
            <ol class="grid gap-2">
                <li v-for="step in sequenceSteps" :key="step.id" class="rounded-md border p-3">
                    <span class="font-medium"
                        >{{ step.position }}.
                        {{ step.kind === 'email' ? t('Email', 'Correo') : t('Wait', 'Esperar') }}</span
                    >
                    <span v-if="step.kind === 'email'" class="ml-2 text-sm text-muted-foreground">{{
                        step.templateName
                    }}</span>
                    <span v-else class="ml-2 text-sm text-muted-foreground"
                        >{{ step.delayDays }} {{ t('days', 'días') }}</span
                    >
                </li>
            </ol>
        </CardContent>
    </Card>
    <Dialog v-model:open="sequenceDialog">
        <DialogContent class="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
            <DialogHeader>
                <DialogTitle>{{ t('New sequence', 'Nueva secuencia') }}</DialogTitle>
                <DialogDescription
                    >{{
                        t(
                            'This sequence starts only after an Owner activates it.',
                            'Esta secuencia comienza solo después de que un propietario la active.',
                        )
                    }}
                </DialogDescription>
            </DialogHeader>
            <Form
                v-slot="{ errors, processing }"
                :action="mutationUrl(path + '/sequences', 'sequences')"
                class="grid gap-4"
                method="post"
                @success="
                    sequenceDialog = false;
                    sequenceName = '';
                    sequenceStepsForm = [];
                "
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="sequence-name-label"
                        :text="t('Sequence name', 'Nombre de la secuencia')"
                        for="sequence-name"
                    />
                    <Input
                        id="sequence-name"
                        v-model="sequenceName"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                        aria-labelledby="sequence-name-label"
                        maxlength="120"
                        name="name"
                        required
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <FieldSet v-for="(step, index) in sequenceStepsForm" :key="index" class="rounded-lg border p-4">
                    <FieldLegend variant="label">{{ t('Step ', 'Paso ') }}{{ index + 1 }}</FieldLegend>
                    <input :name="`steps[${index}][kind]`" :value="step.kind" type="hidden" />
                    <FieldGroup class="grid gap-3 sm:grid-cols-2">
                        <Field v-if="step.kind === 'email'">
                            <FieldLabel
                                :for="`sequence-template-${index}`"
                                :text="t('Email template', 'Plantilla de correo')"
                            />
                            <NativeSelect
                                :id="`sequence-template-${index}`"
                                v-model="step.template_id"
                                :disabled="processing"
                                :name="`steps[${index}][template_id]`"
                                required
                            >
                                <option value="">
                                    {{ t('Select a Template', 'Selecciona una plantilla') }}
                                </option>
                                <option v-for="template in templates" :key="template.id" :value="String(template.id)">
                                    {{ template.name }}
                                </option>
                            </NativeSelect>
                            <input :name="`steps[${index}][delay_days]`" type="hidden" value="0" />
                        </Field>
                        <Field v-else>
                            <FieldLabel :for="`sequence-wait-${index}`" :text="t('Wait days', 'Días de espera')" />
                            <Input
                                :id="`sequence-wait-${index}`"
                                v-model="step.delay_days"
                                :disabled="processing"
                                :name="`steps[${index}][delay_days]`"
                                max="365"
                                min="1"
                                required
                                type="number"
                            />
                        </Field>
                    </FieldGroup>
                    <Button
                        :disabled="processing || sequenceStepsForm.length <= 1"
                        size="sm"
                        type="button"
                        variant="ghost"
                        @click="removeSequenceStep(index)"
                    >
                        {{ t('Remove step', 'Eliminar paso') }}
                    </Button>
                </FieldSet>
                <FieldError v-if="errors.steps" :errors="[errors.steps]" />
                <div class="flex flex-wrap gap-2">
                    <Button
                        :disabled="processing || sequenceStepsForm.length >= 20"
                        type="button"
                        variant="outline"
                        @click="addSequenceStep('email')"
                    >
                        {{ t('Add Email step', 'Añadir paso Email') }}
                    </Button>
                    <Button
                        :disabled="processing || sequenceStepsForm.length >= 20"
                        type="button"
                        variant="outline"
                        @click="addSequenceStep('wait')"
                    >
                        {{ t('Add Wait step', 'Añadir paso Espera') }}
                    </Button>
                </div>
                <Button :disabled="processing" type="submit"
                    >{{ t('Save sequence as Draft', 'Guardar secuencia como borrador') }}
                </Button>
            </Form>
        </DialogContent>
    </Dialog>
</template>
