<script lang="ts" setup>
import { Link, router } from '@inertiajs/vue3';
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './WorkspaceShell.vue';
import { message, post } from '@/lib/workspace-requests';

const props = defineProps<{
    archivedWorkspaces: { id: string; name: string }[];
    csrfToken: string;
}>();
const busy = ref(false);
const error = ref('');
const { t } = useI18n();

async function restore(id: string) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        const result = await post('/workspaces/' + id + '/actions', { action: 'restore' }, props.csrfToken);
        if (result.next) router.visit(result.next);
    } catch (reason) {
        error.value = message(reason);
    } finally {
        busy.value = false;
    }
}
</script>
<template>
    <WorkspaceShell :title="t('workspaces.archived.title')">
        <div class="flex flex-wrap items-center justify-between gap-3">
            <h1 class="text-2xl font-semibold tracking-tight">
                {{ t('workspaces.archived.title') }}
            </h1>
            <Button as-child variant="outline">
                <Link href="/workspaces">{{ t('workspaces.all') }}</Link>
            </Button>
        </div>
        <Alert v-if="error" variant="destructive">
            <AlertDescription>{{ error }}</AlertDescription>
        </Alert>
        <Card>
            <CardHeader>
                <CardTitle>{{ t('workspaces.archived.recoverTitle') }} </CardTitle>
                <CardDescription>{{ t('workspaces.archived.recoverDescription') }} </CardDescription>
            </CardHeader>
            <CardContent>
                <Table v-if="archivedWorkspaces.length">
                    <TableHeader>
                        <TableRow>
                            <TableHead>{{ t('workspaces.table.workspace') }} </TableHead>
                            <TableHead class="text-right">{{ t('workspaces.table.actions') }}</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <TableRow v-for="space in archivedWorkspaces" :key="space.id">
                            <TableCell>{{ space.name }}</TableCell>
                            <TableCell class="text-right">
                                <Button :disabled="busy" size="sm" variant="outline" @click="restore(space.id)"
                                    >{{ t('workspaces.archived.restore') }}
                                </Button>
                            </TableCell>
                        </TableRow>
                    </TableBody>
                </Table>
                <Empty v-else>
                    <EmptyHeader>
                        <EmptyTitle>{{ t('workspaces.archived.emptyTitle') }} </EmptyTitle>
                        <EmptyDescription>{{ t('workspaces.archived.emptyDescription') }} </EmptyDescription>
                    </EmptyHeader>
                </Empty>
            </CardContent>
        </Card>
    </WorkspaceShell>
</template>
