<script setup lang="ts">
import { Monitor, Moon, Sun } from '@lucide/vue';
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
import { t } from '@/lib/locale';
import { dark, setTheme, themeMode } from '@/lib/theme';

const options = [
    { value: 'light', en: 'Light', es: 'Claro', icon: Sun },
    { value: 'dark', en: 'Dark', es: 'Oscuro', icon: Moon },
    { value: 'system', en: 'System', es: 'Sistema', icon: Monitor },
] as const;

function selectTheme(value: unknown) {
    if (value === 'light' || value === 'dark' || value === 'system') setTheme(value);
}
</script>

<template>
    <DropdownMenu>
        <DropdownMenuTrigger as-child>
            <Button type="button" variant="outline" size="icon-sm" :aria-label="t('Change theme', 'Cambiar tema')">
                <Moon v-if="dark" aria-hidden="true" />
                <Sun v-else aria-hidden="true" />
            </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="min-w-36">
            <DropdownMenuGroup>
                <DropdownMenuLabel>{{ t('Theme', 'Tema') }}</DropdownMenuLabel>
                <DropdownMenuRadioGroup :model-value="themeMode" @update:model-value="selectTheme">
                    <DropdownMenuRadioItem v-for="option in options" :key="option.value" :value="option.value">
                        <component :is="option.icon" aria-hidden="true" />
                        {{ t(option.en, option.es) }}
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
