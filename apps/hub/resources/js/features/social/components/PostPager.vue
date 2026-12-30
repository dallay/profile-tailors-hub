<script lang="ts" setup>
import { ChevronLeft, ChevronRight } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Pagination, PaginationContent, PaginationNext, PaginationPrevious } from '@/components/ui/pagination';

const props = defineProps<{
    prevCursor: string | null;
    nextCursor: string | null;
    disabled: boolean;
    shown: number;
    total: number;
}>();

const emit = defineEmits<{ next: []; previous: [] }>();
const { t } = useI18n();
const pageSize = 50;
// Reka's pagination counts pages; a keyset page only knows whether a page lies either side.
const pagerPage = computed(() => (props.prevCursor ? 2 : 1));
const pagerPages = computed(() => pagerPage.value + (props.nextCursor ? 1 : 0));
</script>

<template>
    <nav :aria-label="t('social.page.pagination.label')" class="flex flex-wrap items-center justify-end gap-2">
        <Pagination
            :disabled="disabled"
            :items-per-page="pageSize"
            :page="pagerPage"
            :total="pagerPages * pageSize"
            class="mx-0 w-auto justify-end"
            @update:page="(target: number) => (target > pagerPage ? emit('next') : emit('previous'))"
        >
            <PaginationContent>
                <PaginationPrevious size="sm">
                    <ChevronLeft data-icon="inline-start" />
                    {{ t('social.page.pagination.previous') }}
                </PaginationPrevious>
                <span aria-live="polite" class="px-2 text-sm text-muted-foreground tabular-nums">{{
                    t('social.page.pagination.showing', { shown, total })
                }}</span>
                <PaginationNext size="sm">
                    {{ t('social.page.pagination.next') }}
                    <ChevronRight data-icon="inline-end" />
                </PaginationNext>
            </PaginationContent>
        </Pagination>
    </nav>
</template>
