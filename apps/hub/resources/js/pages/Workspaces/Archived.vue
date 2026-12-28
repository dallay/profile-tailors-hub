<script lang="ts" setup>
import { Link, router } from '@inertiajs/vue3';
import { ref } from 'vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './WorkspaceShell.vue';
import { message, post } from '@/lib/workspace-requests';
import { t } from '@/lib/locale';

const props = defineProps<{
    archivedWorkspaces: { id: string; name: string }[];
    csrfToken: string;
}>();
const busy = ref(false);
const error = ref('');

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
    <WorkspaceShell :title="t('Archived workspaces', 'Espacios archivados')">
        <div class="flex flex-wrap items-center justify-between gap-3">
            <h1 class="text-2xl font-semibold tracking-tight">
                {{ t('Archived workspaces', 'Espacios archivados') }}
            </h1>
            <Button as-child variant="outline">
                <Link href="/workspaces">{{ t('All workspaces', 'Todos los espacios') }}</Link>
            </Button>
        </div>
        <Alert v-if="error" variant="destructive">
            <AlertDescription>{{ error }}</AlertDescription>
        </Alert>
        <Card>
            <CardHeader>
                <CardTitle>{{ t('Recover a workspace', 'Recuperar un espacio') }} </CardTitle>
                <CardDescription
                    >{{
                        t(
                            'An empty workspace can be restored for 30 days.',
                            'Puedes restaurar un espacio vacío durante 30 días.',
                        )
                    }}
                </CardDescription>
            </CardHeader>
            <CardContent>
                <Table v-if="archivedWorkspaces.length">
                    <TableHeader>
                        <TableRow>
                            <TableHead>{{ t('Workspace', 'Espacio de trabajo') }} </TableHead>
                            <TableHead class="text-right">{{ t('Actions', 'Acciones') }}</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <TableRow v-for="space in archivedWorkspaces" :key="space.id">
                            <TableCell>{{ space.name }}</TableCell>
                            <TableCell class="text-right">
                                <Button :disabled="busy" size="sm" variant="outline" @click="restore(space.id)"
                                    >{{ t('Restore', 'Restaurar') }}
                                </Button>
                            </TableCell>
                        </TableRow>
                    </TableBody>
                </Table>
                <Empty v-else>
                    <EmptyHeader>
                        <EmptyTitle>{{ t('No recoverable workspaces', 'No hay espacios para recuperar') }} </EmptyTitle>
                        <EmptyDescription
                            >{{
                                t(
                                    'Archived workspaces you can restore will appear here.',
                                    'Aquí aparecerán los espacios archivados que puedes restaurar.',
                                )
                            }}
                        </EmptyDescription>
                    </EmptyHeader>
                </Empty>
            </CardContent>
        </Card>
    </WorkspaceShell>
</template>
