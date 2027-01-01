<script lang="ts" setup>
import { Head } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import LanguageSwitcher from '@/components/LanguageSwitcher.vue';
import ThemeSwitcher from '@/components/ThemeSwitcher.vue';
import DashboardSidebar from '@/components/dashboard/DashboardSidebar.vue';
import ProductRail from '@/components/dashboard/ProductRail.vue';
import { Separator } from '@/components/ui/separator';
import { SidebarInset, SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar';
import { escapeHeadText } from '@/lib/head-text';

defineProps<{ title: string; section?: string }>();
const { t } = useI18n();
</script>

<template>
    <Head><title>{{ escapeHeadText(title) }}</title></Head>
    <SidebarProvider class="flex-col md:flex-row" style="--sidebar-width: 14rem">
        <a class="skip-link" href="#main-content">{{ t('common.navigation.skipToMain') }}</a>
        <ProductRail />
        <DashboardSidebar />
        <SidebarInset class="min-w-0">
            <header class="flex min-h-14 shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-b px-4 py-2 sm:px-6">
                <SidebarTrigger :aria-label="t('common.navigation.toggleNavigation')" />
                <Separator
                    class="data-[orientation=vertical]:h-4 data-[orientation=vertical]:self-center"
                    orientation="vertical"
                />
                <span class="min-w-0 flex-1 truncate text-sm font-medium">{{ section ?? title }}</span>
                <div v-if="$slots.toolbar" class="max-w-full">
                    <slot name="toolbar" />
                </div>
                <div class="ml-auto flex shrink-0 items-center gap-2">
                    <LanguageSwitcher />
                    <ThemeSwitcher />
                </div>
            </header>
            <main id="main-content" class="@container/main flex min-w-0 flex-col gap-6 p-4 sm:p-6" tabindex="-1">
                <slot />
            </main>
        </SidebarInset>
    </SidebarProvider>
</template>
