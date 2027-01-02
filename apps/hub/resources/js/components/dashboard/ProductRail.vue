<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import {
    CalendarDays,
    LayoutDashboard,
    Lightbulb,
    Link2,
    Mail,
    MessageCircle,
    Send,
    Settings2,
    UsersRound,
} from '@lucide/vue';
import { computed, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useSidebar } from '@/components/ui/sidebar';
import SidebarChangelog from '@/shared/components/SidebarChangelog.vue';
import { cn } from 'cn';
import {
    type EnabledFeatures,
    productForUrl,
    productRailItems,
    type ProductRailItem,
} from '@/lib/application-navigation';

const { t } = useI18n();
const page = usePage<{
    activeWorkspace?: { id: string } | null;
    appVersion: string;
    features?: EnabledFeatures | null;
}>();
const { isMobile } = useSidebar();
const items = computed(() => productRailItems(page.props.activeWorkspace?.id, page.props.features));
const products = computed(() => items.value.filter((item) => item.id !== 'settings' && item.id !== 'workspaces'));
const utilityItems = computed(() => items.value.filter((item) => item.id === 'settings' || item.id === 'workspaces'));
const icons: Record<ProductRailItem['icon'], Component> = {
    calendar: CalendarDays,
    dashboard: LayoutDashboard,
    lightbulb: Lightbulb,
    links: Link2,
    mail: Mail,
    message: MessageCircle,
    send: Send,
    settings: Settings2,
    users: UsersRound,
};

function isActive(item: ProductRailItem) {
    const pathname = page.url.split(/[?#]/)[0];
    if (item.id === 'workspaces') return pathname === '/workspaces' || pathname === '/workspaces/archived';
    return productForUrl(page.url) === item.id && (item.id !== 'overview' || pathname === '/');
}
</script>

<template>
    <aside
        data-slot="product-rail"
        class="sticky top-0 z-30 flex h-14 w-full shrink-0 items-center justify-between overflow-x-auto border-b bg-sidebar px-2 text-sidebar-foreground md:h-svh md:w-16 md:flex-col md:justify-start md:overflow-visible md:border-b-0 md:border-r md:px-2 md:py-3"
    >
        <Link
            href="/"
            aria-label="PT Profile Tailors"
            class="flex size-10 shrink-0 items-center justify-center rounded-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
            <img :src="'/brand/app-icon.svg'" alt="" width="40" height="40" class="size-10" />
        </Link>
        <nav
            :aria-label="t('common.navigation.productRail')"
            class="flex shrink-0 items-center gap-1 md:mt-4 md:flex-col"
        >
            <div v-for="item in products" :key="item.id" class="shrink-0">
                <Tooltip>
                    <TooltipTrigger as-child>
                        <Button
                            as-child
                            variant="ghost"
                            size="icon"
                            :class="cn(isActive(item) && 'bg-sidebar-accent text-sidebar-accent-foreground')"
                        >
                            <Link
                                :href="item.href"
                                :aria-label="t(item.label)"
                                :aria-current="isActive(item) ? 'page' : undefined"
                                :title="t(item.label)"
                            >
                                <component :is="icons[item.icon]" aria-hidden="true" />
                            </Link>
                        </Button>
                    </TooltipTrigger>
                    <TooltipContent :side="isMobile ? 'bottom' : 'right'">
                        {{ t(item.label) }}
                    </TooltipContent>
                </Tooltip>
            </div>
        </nav>
        <div class="flex shrink-0 items-center gap-1 md:mt-auto md:flex-col">
            <SidebarChangelog :version="page.props.appVersion" />
            <nav
                :aria-label="t('common.navigation.workspaceSettingsAndWorkspaces')"
                class="flex shrink-0 items-center gap-1 md:flex-col"
            >
                <div v-for="item in utilityItems" :key="item.id" class="shrink-0">
                    <Tooltip>
                        <TooltipTrigger as-child>
                            <Button
                                as-child
                                variant="ghost"
                                size="icon"
                                :class="cn(isActive(item) && 'bg-sidebar-accent text-sidebar-accent-foreground')"
                            >
                                <Link
                                    :href="item.href"
                                    :aria-label="t(item.label)"
                                    :aria-current="isActive(item) ? 'page' : undefined"
                                    :data-workspace-tour="item.id === 'settings' ? 'settings' : undefined"
                                    :title="t(item.label)"
                                >
                                    <component :is="icons[item.icon]" aria-hidden="true" />
                                </Link>
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent :side="isMobile ? 'bottom' : 'right'">
                            {{ t(item.label) }}
                        </TooltipContent>
                    </Tooltip>
                </div>
            </nav>
        </div>
    </aside>
</template>
