<script lang="ts" setup>
import { Form } from '@inertiajs/vue3';
import { nextTick, ref, useId } from 'vue';
import { Plus, Trash2 } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Switch } from '@/components/ui/switch';
import { t } from '@/lib/locale';

type Schedule = {
    enabled: boolean;
    timeZone: string;
    slots: { weekday: number; localTime: string }[];
};
const props = defineProps<{
    schedule: Schedule;
    workspaceId: string;
    network: 'linkedin' | 'threads';
}>();
const timeZoneListId = useId();
const timeZones = [...new Set(['UTC', ...Intl.supportedValuesOf('timeZone')])];
const weekdays: { value: string; label: [string, string] }[] = [
    { value: '1', label: ['Monday', 'Lunes'] },
    { value: '2', label: ['Tuesday', 'Martes'] },
    { value: '3', label: ['Wednesday', 'Miércoles'] },
    { value: '4', label: ['Thursday', 'Jueves'] },
    { value: '5', label: ['Friday', 'Viernes'] },
    { value: '6', label: ['Saturday', 'Sábado'] },
    { value: '7', label: ['Sunday', 'Domingo'] },
];
const enabled = ref(props.schedule.enabled);
const timeZone = ref(props.schedule.timeZone);
const slots = ref(
    props.schedule.slots.map((slot) => ({
        weekday: String(slot.weekday),
        local_time: slot.localTime,
    })),
);

function addSlot() {
    slots.value.push({ weekday: '1', local_time: '09:00' });
}

function removeSlot(index: number) {
    slots.value.splice(index, 1);
    if (!slots.value.length) enabled.value = false;
}

function focusFirstError(errors: Record<string, string>) {
    const first = Object.keys(errors)[0];
    const slot = /^slots\.(\d+)\.(weekday|local_time)$/.exec(first ?? '');
    const addSlotButtonId = slots.value.length ? 'add-posting-slot' : 'add-posting-slot-empty';
    const id =
        first === 'time_zone' ? 'posting-time-zone' : slot ? `posting-slot-${slot[1]}-${slot[2]}` : addSlotButtonId;
    void nextTick(() => document.getElementById(id)?.focus());
}
</script>

<template>
    <Form
        :action="`/w/${workspaceId}/publishing/schedule?network=${network}`"
        method="post"
        aria-labelledby="posting-schedule-title"
        class="grid max-w-3xl gap-5"
        v-slot="{ errors, processing, wasSuccessful, clearErrors }"
        @error="focusFirstError"
    >
        <input type="hidden" name="enabled" :value="enabled ? 'true' : 'false'" />
        <h2 id="posting-schedule-title" class="text-xl font-semibold">
            {{ t('Posting schedule', 'Horario de publicación') }}
        </h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Queue selects the next enabled local time. Nonexistent or repeated daylight-saving times are skipped.',
                    'La cola selecciona la próxima hora local habilitada. Se omiten las horas inexistentes o repetidas por el cambio de horario.',
                )
            }}
        </p>

        <FieldSet class="rounded-xl border p-4">
            <FieldLegend variant="label">{{ t('Weekly schedule', 'Horario semanal') }}</FieldLegend>
            <FieldDescription>{{
                t(
                    'Choose the days and local times available to Queue.',
                    'Elige los días y horas locales disponibles para la cola.',
                )
            }}</FieldDescription>

            <Field :data-disabled="processing || !slots.length ? 'true' : undefined" orientation="horizontal">
                <Switch
                    id="posting-schedule-enabled"
                    v-model="enabled"
                    :disabled="processing || !slots.length"
                    :aria-invalid="Boolean(errors.enabled)"
                    :aria-describedby="
                        errors.enabled ? 'posting-schedule-enabled-error' : 'posting-schedule-enabled-help'
                    "
                />
                <FieldContent>
                    <FieldLabel
                        for="posting-schedule-enabled"
                        :text="t('Enable posting schedule', 'Activar horario de publicación')"
                    />
                    <FieldDescription id="posting-schedule-enabled-help">{{
                        t(
                            'Queue uses these slots for this channel and workspace member.',
                            'La cola usa estos horarios para este canal y miembro del espacio.',
                        )
                    }}</FieldDescription>
                    <FieldError v-if="errors.enabled" id="posting-schedule-enabled-error" :errors="[errors.enabled]" />
                </FieldContent>
            </Field>

            <Field :data-invalid="errors.time_zone ? 'true' : undefined">
                <FieldLabel
                    id="posting-time-zone-label"
                    for="posting-time-zone"
                    :text="t('Time zone', 'Zona horaria')"
                />
                <FieldDescription id="posting-time-zone-help">{{
                    t(
                        'Enter an IANA time zone such as America/Los_Angeles.',
                        'Escribe una zona horaria IANA, como America/Los_Angeles.',
                    )
                }}</FieldDescription>
                <Input
                    id="posting-time-zone"
                    aria-labelledby="posting-time-zone-label"
                    v-model="timeZone"
                    name="time_zone"
                    :list="timeZoneListId"
                    maxlength="64"
                    required
                    autocomplete="off"
                    autocapitalize="none"
                    spellcheck="false"
                    :aria-invalid="Boolean(errors.time_zone)"
                    :aria-describedby="errors.time_zone ? 'posting-time-zone-error' : 'posting-time-zone-help'"
                    @input="clearErrors('time_zone')"
                />
                <datalist :id="timeZoneListId">
                    <option v-for="timeZone in timeZones" :key="timeZone" :value="timeZone" />
                </datalist>
                <FieldError v-if="errors.time_zone" id="posting-time-zone-error" :errors="[errors.time_zone]" />
            </Field>

            <FieldSet class="rounded-lg border p-4">
                <FieldLegend variant="label">{{ t('Posting slots', 'Horarios disponibles') }}</FieldLegend>
                <FieldDescription>{{
                    t('Each slot can be used once per week.', 'Cada horario puede utilizarse una vez por semana.')
                }}</FieldDescription>
                <Empty v-if="!slots.length">
                    <EmptyHeader>
                        <EmptyTitle>{{ t('No posting times yet', 'Todavía no hay horarios') }}</EmptyTitle>
                        <EmptyDescription>{{
                            t(
                                'Add a day and time before enabling Queue.',
                                'Añade un día y una hora antes de activar la cola.',
                            )
                        }}</EmptyDescription>
                    </EmptyHeader>
                    <EmptyContent>
                        <Button
                            id="add-posting-slot-empty"
                            type="button"
                            variant="outline"
                            @click="
                                addSlot();
                                clearErrors('slots');
                            "
                        >
                            <Plus data-icon="inline-start" />{{ t('Add time slot', 'Añadir horario') }}
                        </Button>
                    </EmptyContent>
                </Empty>
                <FieldGroup v-else class="gap-3">
                    <FieldSet v-for="(slot, index) in slots" :key="index" class="rounded-md border p-3">
                        <FieldLegend variant="label">{{ t('Slot ', 'Horario ') }}{{ index + 1 }}</FieldLegend>
                        <FieldGroup class="grid gap-3 sm:grid-cols-2">
                            <Field :data-invalid="errors[`slots.${index}.weekday`] ? 'true' : undefined">
                                <FieldLabel
                                    :for="`posting-slot-${index}-weekday`"
                                    :text="t('Day of week', 'Día de la semana')"
                                />
                                <NativeSelect
                                    :id="`posting-slot-${index}-weekday`"
                                    v-model="slot.weekday"
                                    :name="`slots[${index}][weekday]`"
                                    required
                                    :aria-invalid="Boolean(errors[`slots.${index}.weekday`])"
                                    :aria-describedby="
                                        errors[`slots.${index}.weekday`]
                                            ? `posting-slot-${index}-weekday-error`
                                            : undefined
                                    "
                                    @update:model-value="clearErrors(`slots.${index}.weekday`)"
                                >
                                    <option v-for="day in weekdays" :key="day.value" :value="day.value">
                                        {{ t(...day.label) }}
                                    </option>
                                </NativeSelect>
                                <FieldError
                                    v-if="errors[`slots.${index}.weekday`]"
                                    :id="`posting-slot-${index}-weekday-error`"
                                    :errors="[errors[`slots.${index}.weekday`]]"
                                />
                            </Field>
                            <Field :data-invalid="errors[`slots.${index}.local_time`] ? 'true' : undefined">
                                <FieldLabel
                                    :for="`posting-slot-${index}-local_time`"
                                    :text="t('Local time', 'Hora local')"
                                />
                                <Input
                                    :id="`posting-slot-${index}-local_time`"
                                    v-model="slot.local_time"
                                    :name="`slots[${index}][local_time]`"
                                    type="time"
                                    required
                                    :aria-invalid="Boolean(errors[`slots.${index}.local_time`])"
                                    :aria-describedby="
                                        errors[`slots.${index}.local_time`]
                                            ? `posting-slot-${index}-local_time-error`
                                            : undefined
                                    "
                                    @input="clearErrors(`slots.${index}.local_time`)"
                                />
                                <FieldError
                                    v-if="errors[`slots.${index}.local_time`]"
                                    :id="`posting-slot-${index}-local_time-error`"
                                    :errors="[errors[`slots.${index}.local_time`]]"
                                />
                            </Field>
                        </FieldGroup>
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            :aria-label="t('Remove slot ', 'Eliminar horario ') + (index + 1)"
                            @click="
                                removeSlot(index);
                                clearErrors('slots');
                            "
                        >
                            <Trash2 data-icon="inline-start" />{{ t('Remove', 'Eliminar') }}
                        </Button>
                    </FieldSet>
                </FieldGroup>
                <FieldError v-if="errors.slots" :errors="[errors.slots]" />
                <Button
                    v-if="slots.length"
                    id="add-posting-slot"
                    type="button"
                    variant="outline"
                    class="mt-3"
                    :disabled="processing || slots.length >= 35"
                    @click="
                        addSlot();
                        clearErrors('slots');
                    "
                >
                    <Plus data-icon="inline-start" />{{ t('Add time slot', 'Añadir horario') }}
                </Button>
            </FieldSet>
        </FieldSet>

        <div class="flex flex-wrap items-center gap-3">
            <Button type="submit" :disabled="processing">
                {{ processing ? t('Saving schedule…', 'Guardando horario…') : t('Save schedule', 'Guardar horario') }}
            </Button>
            <output v-if="wasSuccessful" class="block text-sm text-muted-foreground">
                {{ t('Schedule saved.', 'Horario guardado.') }}
            </output>
        </div>
    </Form>
</template>
