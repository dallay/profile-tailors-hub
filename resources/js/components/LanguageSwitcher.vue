<script setup lang="ts">
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { language, setLanguage, t } from '@/lib/locale';

function selectLanguage(value: unknown) {
    if (value === 'en' || value === 'es') setLanguage(value);
}
</script>

<template>
    <ToggleGroup
        :aria-label="t('Language', 'Idioma')"
        :model-value="language"
        size="sm"
        type="single"
        variant="outline"
        @update:model-value="selectLanguage"
    >
        <ToggleGroupItem value="en" aria-label="EN, English" lang="en">EN</ToggleGroupItem>
        <ToggleGroupItem value="es" aria-label="ES, Español" lang="es">ES</ToggleGroupItem>
    </ToggleGroup>
</template>
