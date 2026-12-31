<script lang="ts" setup>
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import type { PublishingNetworkFilter } from '@/features/social/domain/composer';
import { listTabViews, postListTabs, type PostCounts } from '@/features/social/domain/lists';
import type { PublishingView } from '@/lib/application-navigation';
import { cn } from '@/lib/utils';

type ListTab = (typeof listTabViews)[number];

const props = defineProps<{
    view: PublishingView;
    counts: PostCounts;
    workspaceId: string;
    network: PublishingNetworkFilter;
}>();

const { t } = useI18n();
const tabs = computed(() => postListTabs(props.counts));

function tabClass(tab: ListTab) {
    return cn(
        'inline-flex h-10 items-center gap-2 border-b-2 px-1 text-sm font-medium whitespace-nowrap transition-colors focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none',
        props.view === tab
            ? 'border-foreground text-foreground'
            : 'border-transparent text-muted-foreground hover:text-foreground',
    );
}

function tabLabel(tab: ListTab) {
    const labels = {
        queue: t('social.page.tabs.queue'),
        drafts: t('social.page.tabs.drafts'),
        published: t('social.page.tabs.published'),
        attention: t('social.page.tabs.attention'),
        list: t('social.page.tabs.list'),
    };
    return labels[tab];
}
</script>

<template>
    <nav
        :aria-label="t('social.page.postLists')"
        class="-mx-1 -mb-px max-w-full overflow-x-auto overflow-y-hidden px-1 [scrollbar-width:none]"
    >
        <div class="flex w-max gap-5">
            <Link
                v-for="tab in tabs"
                :key="tab.view"
                :aria-current="view === tab.view ? 'page' : undefined"
                :class="tabClass(tab.view)"
                :href="`/w/${workspaceId}/publishing?view=${tab.view}&network=${network}`"
                preserve-scroll
                preserve-state
                >{{ tabLabel(tab.view) }}
                <Badge class="h-5 min-w-5 px-1.5 tabular-nums" variant="secondary">{{ tab.count }}</Badge></Link
            >
        </div>
    </nav>
</template>
