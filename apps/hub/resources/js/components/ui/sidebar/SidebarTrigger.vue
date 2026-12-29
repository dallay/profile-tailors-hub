<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';

import { PanelLeftIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { useSidebar } from './utils';
import { cn } from 'cn';

const props = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const { toggleSidebar } = useSidebar();
</script>

<template>
    <Button
        :class="cn('', props.class)"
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
