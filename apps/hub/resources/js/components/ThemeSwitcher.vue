<script lang="ts" setup>
import { Monitor, Moon, Sun } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { dark, setTheme, themeMode } from '@/lib/theme';

const { t } = useI18n();
const options = [
    { value: 'light', label: 'common.theme.light', icon: Sun },
    { value: 'dark', label: 'common.theme.dark', icon: Moon },
    { value: 'system', label: 'common.theme.system', icon: Monitor },
] as const;

function selectTheme(value: unknown) {
    if (value === 'light' || value === 'dark' || value === 'system') setTheme(value);
}
</script>

<template>
    <DropdownMenu>
        <DropdownMenuTrigger as-child>
            <Button :aria-label="t('common.theme.change')" size="icon-sm" type="button" variant="outline">
                <Moon v-if="dark" aria-hidden="true" />
                <Sun v-else aria-hidden="true" />
            </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="min-w-36">
            <DropdownMenuGroup>
                <DropdownMenuLabel>{{ t('common.theme.label') }}</DropdownMenuLabel>
                <DropdownMenuRadioGroup :model-value="themeMode" @update:model-value="selectTheme">
                    <DropdownMenuRadioItem v-for="option in options" :key="option.value" :value="option.value">
                        <component :is="option.icon" aria-hidden="true" />
                        {{ t(option.label) }}
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
