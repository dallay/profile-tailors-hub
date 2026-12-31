<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';

import { PanelLeftIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { useSidebar } from './utils';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const { isMobile, open, openMobile, sidebarId, toggleSidebar } = useSidebar();
</script>

<template>
    <Button
        :aria-controls="sidebarId"
        :aria-expanded="isMobile ? openMobile : open"
        :class="
            cn(
                'aria-expanded:bg-transparent aria-expanded:text-current hover:aria-expanded:bg-muted hover:aria-expanded:text-foreground dark:hover:aria-expanded:bg-muted/50',
                props.class,
            )
        "
        data-sidebar="trigger"
        data-slot="sidebar-trigger"
        size="icon-sm"
        variant="ghost"
        @click="toggleSidebar"
    >
        <PanelLeftIcon class="cn-rtl-flip" />
        <span class="sr-only">Toggle Sidebar</span>
    </Button>
</template>
