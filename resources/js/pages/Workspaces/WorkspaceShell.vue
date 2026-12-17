<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import DashboardSidebar from '@/components/dashboard/DashboardSidebar.vue';
import { Separator } from '@/components/ui/separator';
import { SidebarInset, SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar';
import { escapeHeadText } from '@/lib/head-text';
import { t } from '@/lib/locale';

defineProps<{ title: string; section?: string }>();
</script>

<template>
    <Head><title>{{ escapeHeadText(title) }}</title></Head>
    <SidebarProvider>
        <DashboardSidebar />
        <SidebarInset class="min-w-0">
            <header class="flex h-14 shrink-0 items-center gap-3 border-b px-4 sm:px-6">
                <SidebarTrigger :aria-label="t('Toggle navigation', 'Alternar navegación')" />
                <Separator orientation="vertical" class="data-[orientation=vertical]:h-4" />
                <span class="truncate text-sm font-medium">{{ section ?? title }}</span>
                <div v-if="$slots.toolbar" class="ml-auto"><slot name="toolbar" /></div>
            </header>
            <div class="@container/main flex min-w-0 flex-col gap-6 p-4 sm:p-6">
                <slot />
            </div>
        </SidebarInset>
    </SidebarProvider>
</template>
