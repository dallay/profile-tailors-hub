<script setup lang="ts">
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

type Workspace = { id: number; name: string; role: string };
const props = defineProps<{ workspaces: Workspace[]; activeWorkspace?: Workspace | null; csrfToken: string }>();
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
    <WorkspaceShell title="Workspaces">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">Workspaces</h1>
                <p class="text-sm text-muted-foreground">Manage the workspaces you belong to.</p>
            </div>
            <div class="flex flex-wrap gap-2">
                <Button as-child variant="outline"
                    ><Link href="/workspaces/archived"><Archive />Archived</Link></Button
                >
                <CreateWorkspaceDialog v-model:open="createOpen" :csrf-token="csrfToken" input-id="new-workspace">
                    <DialogTrigger as-child
                        ><Button><Plus />New workspace</Button></DialogTrigger
                    >
                </CreateWorkspaceDialog>
            </div>
        </div>
        <Alert v-if="error" variant="destructive"><AlertDescription>{{ error }}</AlertDescription></Alert>
        <Card>
            <CardHeader
                ><CardTitle>Your workspaces</CardTitle
                ><CardDescription>Switch your current workspace or open its settings.</CardDescription></CardHeader
            >
            <CardContent class="flex flex-col gap-4">
                <TextInput
                    v-model="query"
                    type="search"
                    aria-label="Search workspaces"
                    placeholder="Search workspaces…"
                    class="max-w-xs"
                />
                <div v-if="filtered.length" class="rounded-md border">
                    <Table>
                        <TableHeader
                            ><TableRow
                                ><TableHead>Workspace</TableHead><TableHead>Role</TableHead
                                ><TableHead class="w-12"><span class="sr-only">Actions</span></TableHead></TableRow
                            ></TableHeader
                        >
                        <TableBody>
                            <TableRow v-for="space in filtered" :key="space.id">
                                <TableCell>
                                    <div class="flex flex-wrap items-center gap-2">
                                        <Link
                                            :href="'/workspaces/' + space.id"
                                            class="font-medium break-words hover:underline"
                                            >{{ space.name }}</Link
                                        >
                                        <Badge v-if="space.id === activeWorkspace?.id" variant="outline">Current</Badge>
                                    </div>
                                </TableCell>
                                <TableCell
                                    ><Badge variant="secondary" class="capitalize">{{ space.role }}</Badge></TableCell
                                >
                                <TableCell>
                                    <DropdownMenu>
                                        <DropdownMenuTrigger as-child
                                            ><Button
                                                variant="ghost"
                                                size="icon-sm"
                                                :aria-label="'Actions for ' + space.name"
                                                ><Ellipsis /></Button
                                        ></DropdownMenuTrigger>
                                        <DropdownMenuContent align="end">
                                            <DropdownMenuGroup>
                                                <DropdownMenuItem as-child
                                                    ><Link :href="'/workspaces/' + space.id"
                                                        >Workspace settings</Link
                                                    ></DropdownMenuItem
                                                >
                                                <DropdownMenuItem
                                                    :disabled="busy"
                                                    @select="submit('/workspaces/' + space.id + '/select', {}, true)"
                                                    >Switch workspace</DropdownMenuItem
                                                >
                                            </DropdownMenuGroup>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </div>
                <Empty v-else>
                    <EmptyHeader
                        ><EmptyMedia variant="icon"><UsersRound /></EmptyMedia
                        ><EmptyTitle>No workspaces found</EmptyTitle>
                        <EmptyDescription>{{
                            query ? 'Try a different search.' : 'Create a workspace or join one with an invitation.'
                        }}</EmptyDescription></EmptyHeader
                    >
                </Empty>
            </CardContent>
        </Card>
        <Card>
            <CardHeader
                ><CardTitle>Join a workspace</CardTitle
                ><CardDescription
                    >Use the invitation link shared with your verified account.</CardDescription
                ></CardHeader
            >
            <CardContent>
                <form
                    class="flex flex-wrap items-end gap-3"
                    @submit.prevent="submit('/workspaces/invitations/accept', { token: inviteCode(token) })"
                >
                    <Field class="min-w-0 flex-1 basis-52">
                        <FieldLabel for="invite-link" text="Invitation link or code" />
                        <TextInput id="invite-link" v-model="token" autocomplete="off" required />
                    </Field>
                    <Button :disabled="busy" variant="outline">Accept invitation</Button>
                </form>
            </CardContent>
        </Card>
    </WorkspaceShell>
</template>
