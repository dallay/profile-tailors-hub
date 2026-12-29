<script lang="ts" setup>
import { ChevronLeft, ChevronRight } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';

defineProps<{ periodLabel: string }>();

const emit = defineEmits<{ move: [step: number]; today: [] }>();
const { t } = useI18n();
</script>

<template>
    <div class="flex min-w-0 flex-wrap items-center gap-1 pb-3">
        <Button :aria-label="t('social.page.previous')" size="icon-sm" variant="ghost" @click="emit('move', -1)">
            <ChevronLeft />
        </Button>
        <Button :aria-label="t('social.page.next')" size="icon-sm" variant="ghost" @click="emit('move', 1)">
            <ChevronRight />
        </Button>
        <span aria-live="polite" class="min-w-0 px-1 text-base font-semibold sm:px-2" data-testid="calendar-period">
            {{ periodLabel }}
        </span>
        <Button size="sm" variant="outline" @click="emit('today')">{{ t('social.page.today') }}</Button>
    </div>
</template>
