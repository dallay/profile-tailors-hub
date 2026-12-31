<script lang="ts" setup>
import { Lightbulb, Lock } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import type { IdeaTemplate } from '@/features/ideas/domain/templates';

defineProps<{ template: IdeaTemplate; busy: boolean }>();
const emit = defineEmits<{ open: []; use: [] }>();
const { t } = useI18n();
</script>

<template>
    <article
        class="relative flex h-full flex-col gap-2 rounded-lg border bg-card p-4 shadow-xs transition-colors hover:border-foreground/20 focus-within:ring-2 focus-within:ring-ring"
    >
        <div class="flex items-start gap-2">
            <span v-if="template.icon" aria-hidden="true" class="text-xl leading-none">{{ template.icon }}</span>
            <h3 class="text-sm leading-snug font-medium break-words">
                <button
                    class="text-left after:absolute after:inset-0 focus-visible:outline-none"
                    type="button"
                    @click="emit('open')"
                >
                    {{ template.title }}
                </button>
            </h3>
        </div>
        <p v-if="template.description" class="text-sm break-words text-muted-foreground">
            {{ template.description }}
        </p>
        <p v-else-if="template.body" class="line-clamp-4 text-sm break-words whitespace-pre-line text-muted-foreground">
            {{ template.body }}
        </p>
        <footer class="mt-auto flex items-center justify-between gap-2 pt-1 text-xs text-muted-foreground">
            <span v-if="template.visibility === 'private'" class="inline-flex items-center gap-1">
                <Lock aria-hidden="true" class="size-3" />{{ t('ideas.card.private') }}
            </span>
            <span v-else-if="!template.mine" class="truncate">
                {{ t('ideas.card.by', { author: template.author }) }}
            </span>
            <span v-else />
            <Button
                :aria-label="t('ideas.templates.useNamed', { template: template.title })"
                :disabled="busy"
                class="relative z-10"
                size="sm"
                variant="outline"
                @click="emit('use')"
            >
                <Lightbulb data-icon="inline-start" />{{ t('ideas.templates.use') }}
            </Button>
        </footer>
    </article>
</template>
