<script lang="ts" setup>
import { Form } from '@inertiajs/vue3';
import { computed, nextTick, ref, useId, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Plus, Trash2 } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import SettingsSection from '@/modules/social/presentation/components/SettingsSection.vue';
import { channelDisplayName, type PublishingChannelKey } from '@/modules/social/domain/composer';

type Schedule = {
    enabled: boolean;
    timeZone: string;
    slots: { weekday: number; localTime: string }[];
};
const props = withDefaults(
    defineProps<{
        schedule: Schedule;
        workspaceId: string;
        network: PublishingChannelKey;
        /** The account whose schedule this is: the one the channel posts through. */
        account?: string | null;
        /** A shared account's schedule is an owner's to change; others read it. */
        editable?: boolean;
    }>(),
    { account: null, editable: true },
);
const { t } = useI18n();
const networkName = computed(() => channelDisplayName(props.network));
const timeZoneListId = useId();
const timeZones = [...new Set(['UTC', ...Intl.supportedValuesOf('timeZone')])];
const weekdays = ['1', '2', '3', '4', '5', '6', '7'];
const enabled = ref(props.schedule.enabled);
const timeZone = ref(props.schedule.timeZone);
const slots = ref(
    props.schedule.slots.map((slot) => ({
        weekday: String(slot.weekday),
        local_time: slot.localTime,
    })),
);

function syncFromSchedule(schedule: Schedule) {
    enabled.value = schedule.enabled;
    timeZone.value = schedule.timeZone;
    slots.value = schedule.slots.map((slot) => ({
        weekday: String(slot.weekday),
        local_time: slot.localTime,
    }));
}

watch(
    () => [props.network, props.schedule] as const,
    ([, nextSchedule]) => syncFromSchedule(nextSchedule),
    { deep: true },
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
    const id = errorFieldId(first, slot, addSlotButtonId);
    void nextTick(() => document.getElementById(id)?.focus());
}

/** The control to focus for the first error: the time zone, a slot's field, or the add button. */
function errorFieldId(first: string | undefined, slot: RegExpExecArray | null, fallback: string) {
    if (first === 'time_zone') return 'posting-time-zone';
    if (slot) return `posting-slot-${slot[1]}-${slot[2]}`;
    return fallback;
}
</script>

<template>
    <SettingsSection
        :description="t('social.preferences.intro', { network: networkName })"
        :title="t('social.preferences.title', { network: networkName })"
        title-id="posting-schedule-title"
    >
        <Form
            :action="`/w/${workspaceId}/publishing/schedule?network=${network}`"
            method="post"
            aria-labelledby="posting-schedule-title"
            class="grid gap-8"
            v-slot="{ errors, processing, wasSuccessful, clearErrors }"
            @error="focusFirstError"
        >
            <input type="hidden" name="enabled" :value="enabled ? 'true' : 'false'" />
            <input v-if="account" type="hidden" name="account" :value="account" />
            <p v-if="!editable" class="rounded-lg border bg-muted/50 p-4 text-sm text-muted-foreground">
                {{ t('social.preferences.ownerOnly') }}
            </p>
            <fieldset :disabled="!editable" class="contents">
                <Field
                    :data-disabled="processing || !slots.length ? 'true' : undefined"
                    class="rounded-lg border p-4"
                    orientation="horizontal"
                >
                    <FieldContent>
                        <FieldLabel for="posting-schedule-enabled" :text="t('social.preferences.enable')" />
                        <FieldDescription id="posting-schedule-enabled-help">{{
                            slots.length
                                ? t('social.preferences.enableHelp', { network: networkName })
                                : t('social.preferences.emptyDescription')
                        }}</FieldDescription>
                        <FieldError
                            v-if="errors.enabled"
                            id="posting-schedule-enabled-error"
                            :errors="[errors.enabled]"
                        />
                    </FieldContent>
                    <Switch
                        id="posting-schedule-enabled"
                        v-model="enabled"
                        :disabled="processing || !slots.length"
                        :aria-invalid="Boolean(errors.enabled)"
                        :aria-describedby="
                            errors.enabled ? 'posting-schedule-enabled-error' : 'posting-schedule-enabled-help'
                        "
                    />
                </Field>

                <Field :data-invalid="errors.time_zone ? 'true' : undefined" class="max-w-sm">
                    <FieldLabel
                        id="posting-time-zone-label"
                        for="posting-time-zone"
                        :text="t('social.preferences.timeZone')"
                    />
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
                    <FieldDescription id="posting-time-zone-help">{{
                        t('social.preferences.timeZoneHelp')
                    }}</FieldDescription>
                    <FieldError v-if="errors.time_zone" id="posting-time-zone-error" :errors="[errors.time_zone]" />
                </Field>

                <FieldSet class="gap-3">
                    <FieldLegend variant="label">{{ t('social.preferences.slots') }}</FieldLegend>
                    <FieldDescription>{{ t('social.preferences.slotsHelp') }}</FieldDescription>
                    <div
                        v-if="!slots.length"
                        class="flex flex-wrap items-center justify-between gap-4 rounded-lg border border-dashed p-4"
                    >
                        <p class="text-sm text-muted-foreground">{{ t('social.preferences.emptyTitle') }}</p>
                        <Button
                            id="add-posting-slot-empty"
                            type="button"
                            variant="outline"
                            @click="
                                addSlot();
                                clearErrors('slots');
                            "
                        >
                            <Plus data-icon="inline-start" />{{ t('social.preferences.addSlot') }}
                        </Button>
                    </div>
                    <ol v-else class="divide-y rounded-lg border">
                        <li v-for="(slot, index) in slots" :key="index" class="grid gap-2 p-3">
                            <fieldset class="flex flex-wrap items-center gap-2">
                                <legend class="sr-only">
                                    {{ t('social.preferences.slot', { number: index + 1 }) }}
                                </legend>
                                <label :for="`posting-slot-${index}-weekday`" class="sr-only">{{
                                    t('social.preferences.weekday')
                                }}</label>
                                <NativeSelect
                                    :id="`posting-slot-${index}-weekday`"
                                    v-model="slot.weekday"
                                    :name="`slots[${index}][weekday]`"
                                    class="w-40"
                                    required
                                    :aria-invalid="Boolean(errors[`slots.${index}.weekday`])"
                                    :aria-describedby="
                                        errors[`slots.${index}.weekday`]
                                            ? `posting-slot-${index}-weekday-error`
                                            : undefined
                                    "
                                    @update:model-value="clearErrors(`slots.${index}.weekday`)"
                                >
                                    <option v-for="day in weekdays" :key="day" :value="day">
                                        {{ t(`social.preferences.weekdays.${day}`) }}
                                    </option>
                                </NativeSelect>
                                <label :for="`posting-slot-${index}-local_time`" class="sr-only">{{
                                    t('social.preferences.localTime')
                                }}</label>
                                <Input
                                    :id="`posting-slot-${index}-local_time`"
                                    v-model="slot.local_time"
                                    :name="`slots[${index}][local_time]`"
                                    class="w-32 tabular-nums"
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
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    class="ms-auto"
                                    :aria-label="t('social.preferences.removeSlot', { number: index + 1 })"
                                    @click="
                                        removeSlot(index);
                                        clearErrors('slots');
                                    "
                                >
                                    <Trash2 aria-hidden="true" />
                                </Button>
                            </fieldset>
                            <FieldError
                                v-if="errors[`slots.${index}.weekday`]"
                                :id="`posting-slot-${index}-weekday-error`"
                                :errors="[errors[`slots.${index}.weekday`]]"
                            />
                            <FieldError
                                v-if="errors[`slots.${index}.local_time`]"
                                :id="`posting-slot-${index}-local_time-error`"
                                :errors="[errors[`slots.${index}.local_time`]]"
                            />
                        </li>
                    </ol>
                    <FieldError v-if="errors.slots" :errors="[errors.slots]" />
                    <Button
                        v-if="slots.length"
                        id="add-posting-slot"
                        type="button"
                        variant="outline"
                        class="self-start"
                        :disabled="processing || slots.length >= 35"
                        @click="
                            addSlot();
                            clearErrors('slots');
                        "
                    >
                        <Plus data-icon="inline-start" />{{ t('social.preferences.addSlot') }}
                    </Button>
                </FieldSet>
            </fieldset>

            <div v-if="editable" class="flex flex-wrap items-center gap-3 border-t pt-6">
                <Button type="submit" :disabled="processing">
                    {{ processing ? t('social.preferences.saving') : t('social.preferences.save') }}
                </Button>
                <output v-if="wasSuccessful" class="block text-sm text-muted-foreground">
                    {{ t('social.preferences.saved') }}
                </output>
            </div>
        </Form>
    </SettingsSection>
</template>
