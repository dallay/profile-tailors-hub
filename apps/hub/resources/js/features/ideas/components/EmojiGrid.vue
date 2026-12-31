<script lang="ts" setup>
import { Button } from '@/components/ui/button';
import { emojiThemeNames, emojiThemes } from '@/features/ideas/domain/emoji';
import { cn } from '@/lib/utils';
import { useId } from 'vue';
import { useI18n } from 'vue-i18n';

defineProps<{ selected?: string | null }>();
const emit = defineEmits<{ pick: [emoji: string] }>();
const { t } = useI18n();
const id = useId();
</script>

<template>
    <div class="flex flex-col gap-2">
        <div v-for="theme in emojiThemeNames" :key="theme" class="flex flex-col gap-1">
            <p :id="`${id}-${theme}`" class="text-xs font-medium text-muted-foreground">
                {{ t(`ideas.emoji.${theme}`) }}
            </p>
            <div :aria-labelledby="`${id}-${theme}`" class="grid grid-cols-10 gap-0.5" role="group">
                <Button
                    v-for="emoji in emojiThemes[theme]"
                    :key="emoji"
                    :aria-pressed="selected === undefined ? undefined : selected === emoji"
                    :class="cn('text-lg', selected === emoji && 'bg-accent')"
                    size="icon-sm"
                    type="button"
                    variant="ghost"
                    @click="emit('pick', emoji)"
                >
                    {{ emoji }}
                </Button>
            </div>
        </div>
    </div>
</template>
