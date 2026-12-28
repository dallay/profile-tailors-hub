<script lang="ts" setup>
import { Link, router } from '@inertiajs/vue3';
import { Archive, Ellipsis, Plus, UsersRound } from '@lucide/vue';
import { computed, ref } from 'vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { DialogTrigger } from '@/components/ui/dialog';
import CreateWorkspaceDialog from '@/components/dashboard/CreateWorkspaceDialog.vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input as TextInput } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import WorkspaceShell from './WorkspaceShell.vue';
import { message, post } from '@/lib/workspace-requests';
import { t } from '@/lib/locale';

type Workspace = { id: string; name: string; role: string };
const props = defineProps<{
    workspaces: Workspace[];
    activeWorkspace?: Workspace | null;
    csrfToken: string;
}>();
const query = ref('');
const token = ref('');
const error = ref('');
const busy = ref(false);
const createOpen = ref(false);
const filtered = computed(() =>
    props.workspaces.filter((space) => space.name.toLowerCase().includes(query.value.trim().toLowerCase())),
);

function inviteCode(value: string): string {
    const fragment = value.trim().split('#').pop() || '';
    return new URLSearchParams(fragment).get('invite') || fragment;
}

async function submit(url: string, data: Record<string, string>, switchOnly = false) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        const { next } = await post(url, data, props.csrfToken);
        if (switchOnly) router.visit('/');
        else if (next) router.visit(next);
    } catch (reason) {
        error.value = message(reason);
    } finally {
        busy.value = false;
    }
}
</script>

<template>
    <WorkspaceShell :title="t('Workspaces', 'Espacios de trabajo')">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">
                    {{ t('Workspaces', 'Espacios de trabajo') }}
                </h1>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Manage the workspaces you belong to.',
                            'Administra los espacios de trabajo a los que perteneces.',
                        )
                    }}
                </p>
            </div>
            <div class="flex flex-wrap gap-2">
                <Button as-child variant="outline">
                    <Link href="/workspaces/archived">
                        <Archive />
                        {{ t('Archived', 'Archivados') }}
                    </Link>
                </Button>
                <CreateWorkspaceDialog v-model:open="createOpen" :csrf-token="csrfToken" input-id="new-workspace">
                    <DialogTrigger as-child>
                        <Button>
                            <Plus />
                            {{ t('New workspace', 'Nuevo espacio de trabajo') }}
                        </Button>
                    </DialogTrigger>
                </CreateWorkspaceDialog>
            </div>
        </div>
        <Alert v-if="error" variant="destructive">
            <AlertDescription>{{ error }}</AlertDescription>
        </Alert>
        <Card>
            <CardHeader>
                <CardTitle>{{ t('Your workspaces', 'Tus espacios de trabajo') }} </CardTitle>
                <CardDescription
                    >{{
                        t(
                            'Switch your current workspace or open its settings.',
                            'Cambia de espacio de trabajo o abre su configuración.',
                        )
                    }}
                </CardDescription>
            </CardHeader>
            <CardContent class="flex flex-col gap-4">
                <TextInput
                    v-model="query"
                    :aria-label="t('Search workspaces', 'Buscar espacios de trabajo')"
                    :placeholder="t('Search workspaces…', 'Buscar espacios de trabajo…')"
                    class="max-w-xs"
                    type="search"
                />
                <div v-if="filtered.length" class="rounded-md border">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>{{ t('Workspace', 'Espacio de trabajo') }} </TableHead>
                                <TableHead>{{ t('Role', 'Rol') }} </TableHead>
                                <TableHead class="w-12"
                                    ><span class="sr-only">{{ t('Actions', 'Acciones') }}</span></TableHead
                                >
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow v-for="space in filtered" :key="space.id">
                                <TableCell>
                                    <div class="flex flex-wrap items-center gap-2">
                                        <Link
                                            :href="'/workspaces/' + space.id"
                                            class="font-medium break-words hover:underline"
                                            >{{ space.name }}
                                        </Link>
                                        <Badge v-if="space.id === activeWorkspace?.id" variant="outline"
                                            >{{ t('Current', 'Actual') }}
                                        </Badge>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge class="capitalize" variant="secondary">{{ space.role }}</Badge>
                                </TableCell>
                                <TableCell>
                                    <DropdownMenu>
                                        <DropdownMenuTrigger as-child>
                                            <Button
                                                :aria-label="t('Actions for ', 'Acciones para ') + space.name"
                                                size="icon-sm"
                                                variant="ghost"
                                            >
                                                <Ellipsis />
                                            </Button>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent align="end">
                                            <DropdownMenuGroup>
                                                <DropdownMenuItem as-child>
                                                    <Link :href="'/workspaces/' + space.id"
                                                        >{{ t('Workspace settings', 'Configuración del espacio') }}
                                                    </Link>
                                                </DropdownMenuItem>
                                                <DropdownMenuItem
                                                    :disabled="busy"
                                                    @select="submit('/workspaces/' + space.id + '/select', {}, true)"
                                                    >{{ t('Switch workspace', 'Cambiar de espacio') }}
                                                </DropdownMenuItem>
                                            </DropdownMenuGroup>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </div>
                <Empty v-else>
                    <EmptyHeader>
                        <EmptyMedia variant="icon">
                            <UsersRound />
                        </EmptyMedia>
                        <EmptyTitle
                            >{{ t('No workspaces found', 'No se encontraron espacios de trabajo') }}
                        </EmptyTitle>
                        <EmptyDescription
                            >{{
                                query
                                    ? t('Try a different search.', 'Prueba otra búsqueda.')
                                    : t(
                                          'Create a workspace or join one with an invitation.',
                                          'Crea un espacio o únete con una invitación.',
                                      )
                            }}
                        </EmptyDescription>
                    </EmptyHeader>
                </Empty>
            </CardContent>
        </Card>
        <Card>
            <CardHeader>
                <CardTitle>{{ t('Join a workspace', 'Unirse a un espacio') }} </CardTitle>
                <CardDescription
                    >{{
                        t(
                            'Use the invitation link shared with your verified account.',
                            'Usa el enlace de invitación enviado a tu cuenta verificada.',
                        )
                    }}
                </CardDescription>
            </CardHeader>
            <CardContent>
                <form
                    class="flex flex-wrap items-end gap-3"
                    @submit.prevent="submit('/workspaces/invitations/accept', { token: inviteCode(token) })"
                >
                    <Field class="min-w-0 flex-1 basis-52">
                        <FieldLabel
                            :text="t('Invitation link or code', 'Enlace o código de invitación')"
                            for="invite-link"
                        />
                        <TextInput id="invite-link" v-model="token" autocomplete="off" required />
                    </Field>
                    <Button :disabled="busy" variant="outline"
                        >{{ t('Accept invitation', 'Aceptar invitación') }}
                    </Button>
                </form>
            </CardContent>
        </Card>
    </WorkspaceShell>
</template>
