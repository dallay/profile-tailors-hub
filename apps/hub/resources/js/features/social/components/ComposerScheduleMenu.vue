<script lang="ts" setup>
import { CalendarDays, ChevronDown, ListPlus, Send } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { ScheduleMode } from '@/features/social/domain/composer';

const mode = defineModel<ScheduleMode>({ required: true });
const { t } = useI18n();
const modes = computed(() => [
    { value: 'now' as const, label: t('social.composer.schedule.now'), icon: Send },
    { value: 'next' as const, label: t('social.composer.schedule.next'), icon: ListPlus },
    { value: 'custom' as const, label: t('social.composer.schedule.custom'), icon: CalendarDays },
]);
const current = computed(() => modes.value.find((item) => item.value === mode.value) ?? modes.value[2]);
</script>

<template>
    <DropdownMenu>
        <DropdownMenuTrigger as-child>
            <Button :aria-label="t('social.composer.schedule.trigger', { mode: current.label })" variant="outline">
                <component :is="current.icon" data-icon="inline-start" />
                <span class="max-sm:sr-only">{{ current.label }}</span>
                <ChevronDown data-icon="inline-end" />
            </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
            <DropdownMenuRadioGroup :model-value="mode" @update:model-value="(value) => (mode = value as ScheduleMode)">
                <DropdownMenuRadioItem v-for="item in modes" :key="item.value" :value="item.value">
                    <component :is="item.icon" />
                    {{ item.label }}
                </DropdownMenuRadioItem>
            </DropdownMenuRadioGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
