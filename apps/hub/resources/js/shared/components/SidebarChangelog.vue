<script setup lang="ts">
import { ArrowUpRight, History } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { Update } from '../../../changelog';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { useSidebar } from '@/components/ui/sidebar';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

declare const __HUB_UPDATES__: Record<'en' | 'es', Update[]>;
const props = defineProps<{ version: string }>();
const { locale, t } = useI18n();
const { isMobile } = useSidebar();
const language = computed(() => (locale.value === 'es' ? 'es' : 'en'));
const updates = computed(() => __HUB_UPDATES__[language.value]);
const archive = computed(() => `https://profiletailors.com${language.value === 'es' ? '/es' : ''}/changelog/`);
const articleUrl = (slug: string) => new URL(slug + '/', archive.value).href;
const label = computed(() => `${t('common.changelog.title')} · v${props.version}`);
const dates = computed(() => new Intl.DateTimeFormat(language.value, { dateStyle: 'long', timeZone: 'UTC' }));
</script>

<template>
    <Dialog>
        <Tooltip>
            <TooltipTrigger as-child>
                <DialogTrigger as-child>
                    <Button variant="ghost" size="icon" :aria-label="t('common.changelog.title')">
                        <History aria-hidden="true" />
                    </Button>
                </DialogTrigger>
            </TooltipTrigger>
            <TooltipContent :side="isMobile ? 'bottom' : 'right'">{{ label }}</TooltipContent>
        </Tooltip>
        <DialogContent class="max-h-[85dvh] grid-rows-[auto_minmax(0,1fr)_auto] gap-0 p-0 sm:max-w-xl">
            <DialogHeader class="border-b px-6 py-5">
                <DialogTitle>{{ t('common.changelog.title') }}</DialogTitle>
                <DialogDescription>{{ t('common.changelog.version', { version }) }}</DialogDescription>
            </DialogHeader>
            <ol class="overflow-y-auto overscroll-contain px-6">
                <li v-for="entry in updates" :key="entry.slug" class="relative ml-1 border-l py-5 pl-5">
                    <span
                        aria-hidden="true"
                        class="absolute top-6 -left-1 size-2 rounded-full bg-muted-foreground ring-4 ring-popover in-[li:first-child]:bg-primary"
                    />
                    <time :datetime="entry.date" class="text-xs text-muted-foreground">{{
                        dates.format(new Date(entry.date))
                    }}</time>
                    <h3 class="mt-1 text-base font-semibold">
                        <a
                            :href="articleUrl(entry.slug)"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="hover:underline"
                        >
                            {{ entry.title }} <ArrowUpRight aria-hidden="true" class="inline size-4" />
                        </a>
                    </h3>
                    <p class="mt-1 leading-relaxed text-muted-foreground">{{ entry.summary }}</p>
                </li>
            </ol>
            <a
                :href="archive"
                target="_blank"
                rel="noopener noreferrer"
                class="flex items-center justify-center gap-1 border-t p-4 font-medium hover:underline"
            >
                {{ t('common.changelog.all') }} <ArrowUpRight aria-hidden="true" class="size-4" />
            </a>
        </DialogContent>
    </Dialog>
</template>
