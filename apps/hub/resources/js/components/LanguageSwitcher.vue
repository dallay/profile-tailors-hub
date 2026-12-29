<script lang="ts" setup>
import { Languages } from '@lucide/vue';
import { computed } from 'vue';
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
import { useI18n } from 'vue-i18n';
import { language as currentLocale, setLanguage } from '@/lib/locale';
import { isLocale, LOCALES } from '@/shared/i18n/locales';

const { t } = useI18n();
// Each language is named in itself, so a reader finds theirs whatever the page shows.
const languages = LOCALES.map((value) => {
    const name = new Intl.DisplayNames([value], { type: 'language' }).of(value) ?? value;
    return { value, name: name.charAt(0).toLocaleUpperCase(value) + name.slice(1), code: value.toUpperCase() };
});

const languageButtonLabel = computed(() => `${t('common.language')}: ${currentLocale.value.toUpperCase()}`);

function updateLocale(locale: unknown): void {
    if (isLocale(locale)) setLanguage(locale);
}
</script>

<template>
    <DropdownMenu>
        <DropdownMenuTrigger as-child>
            <Button :aria-label="languageButtonLabel" size="sm" variant="outline">
                <Languages aria-hidden="true" />
                {{ currentLocale.toUpperCase() }}
            </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="min-w-44">
            <DropdownMenuRadioGroup :model-value="currentLocale" @update:model-value="updateLocale">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>{{ t('common.language') }}</DropdownMenuLabel>
                    <DropdownMenuRadioItem v-for="language in languages" :key="language.value" :value="language.value">
                        {{ language.name }}
                        <span class="ml-auto text-xs text-muted-foreground">{{ language.code }}</span>
                    </DropdownMenuRadioItem>
                </DropdownMenuGroup>
            </DropdownMenuRadioGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
