<script lang="ts" setup>
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { Button } from '@/components/ui/button';
import { useI18n } from 'vue-i18n';

defineProps<{ margindropUrl: string | null }>();
const { t } = useI18n();
</script>
<template>
    <WorkspaceShell title="Margindrop">
        <section class="max-w-2xl space-y-4">
            <h1 class="text-2xl font-semibold">Margindrop</h1>
            <p class="text-muted-foreground">
                {{ t('common.feedback.description') }}
            </p>
            <p class="text-sm">
                {{ t('common.feedback.accountNotice') }}
            </p>
            <Button v-if="margindropUrl" as-child
                ><a :href="margindropUrl" rel="noopener noreferrer" target="_blank">{{
                    t('common.feedback.open')
                }}</a></Button
            >
            <p v-else class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{ t('common.feedback.notConfigured') }}
            </p>
        </section>
    </WorkspaceShell>
</template>
