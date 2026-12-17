<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { ref, watch } from 'vue';
import { Ellipsis } from '@lucide/vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input as TextInput } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import WorkspaceShell from './WorkspaceShell.vue';
import { message, post } from '@/lib/workspace-requests';

const props = defineProps<{
    workspace: {
        id: number;
        name: string;
        owner: boolean;
        personal: boolean;
        actor: number;
        members: { user_id: number; name: string; role: string }[];
        invitations: { id: number; email: string; state: string; expires_at: number }[];
    };
    csrfToken: string;
}>();
type FormData = Record<string, string | number>;
const name = ref(props.workspace.name);
const email = ref('');
const password = ref('');
const link = ref('');
const error = ref('');
const success = ref('');
const busy = ref(false);
const tab = ref('general');
const confirmOpen = ref(false);
const confirmation = ref<{ title: string; detail: string; data: FormData }>();

watch(
    () => props.workspace.id,
    () => {
        name.value = props.workspace.name;
        email.value = '';
        password.value = '';
        link.value = '';
        error.value = '';
        success.value = '';
        tab.value = 'general';
        confirmOpen.value = false;
    },
);

watch(
    () => props.workspace.owner,
    (owner) => {
        if (!owner && ['members', 'invitations'].includes(tab.value)) tab.value = 'general';
    },
);

function ask(title: string, detail: string, data: FormData) {
    confirmation.value = { title, detail, data };
    password.value = '';
    error.value = '';
    confirmOpen.value = true;
}

async function submit(path: string, data: FormData) {
    if (busy.value) return;
    const id = props.workspace.id;
    error.value = '';
    success.value = '';
    busy.value = true;
    try {
        const result = await post('/workspaces/' + id + path, data, props.csrfToken);
        confirmOpen.value = false;
        if (result.path) {
            link.value = new URL(result.path, window.location.origin).href;
            email.value = '';
            router.reload();
        } else if (result.next === '/workspaces/' + id) {
            success.value = 'Workspace updated.';
            router.reload();
        } else if (result.next) {
            router.visit(result.next);
        }
    } catch (reason) {
        error.value = message(reason);
    } finally {
        busy.value = false;
        password.value = '';
    }
}

function applyConfirmation() {
    if (!confirmation.value) return;
    const data = confirmation.value.data;
    if (data.action === 'delete' && !password.value) {
        error.value = 'Enter your current password.';
        return;
    }
    void submit('/actions', data.action === 'delete' ? { ...data, password: password.value } : data);
}

function invitationState(invitation: { state: string; expires_at: number }) {
    return invitation.state === 'pending' && invitation.expires_at * 1000 <= Date.now() ? 'expired' : invitation.state;
}
</script>

<template>
    <WorkspaceShell :title="workspace.name" section="Workspace settings">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div class="flex min-w-0 flex-col gap-1">
                <h1 class="text-2xl font-semibold break-words">{{ workspace.name }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{ workspace.personal ? 'Personal workspace' : 'Team workspace' }} ·
                    {{ workspace.owner ? 'Owner' : 'Member' }}
                </p>
            </div>
            <Button as-child variant="outline"><Link href="/workspaces">All workspaces</Link></Button>
        </div>

        <Alert v-if="error && !confirmOpen" variant="destructive"
            ><AlertDescription>{{ error }}</AlertDescription></Alert
        >
        <output v-if="success" class="text-sm text-muted-foreground">{{ success }}</output>
        <Tabs v-model="tab" class="flex flex-col items-start gap-4">
            <TabsList class="h-auto max-w-full flex-wrap justify-start" aria-label="Workspace settings sections">
                <TabsTrigger value="general">General</TabsTrigger>
                <TabsTrigger v-if="workspace.owner" value="members">Members</TabsTrigger>
                <TabsTrigger v-if="workspace.owner && !workspace.personal" value="invitations">Invitations</TabsTrigger>
                <TabsTrigger value="danger">Danger zone</TabsTrigger>
            </TabsList>
            <TabsContent value="general" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>Workspace details</CardTitle
                        ><CardDescription>Manage the name displayed to workspace members.</CardDescription></CardHeader
                    >
                    <CardContent>
                        <form
                            v-if="workspace.owner"
                            class="flex flex-wrap items-end gap-3"
                            @submit.prevent="submit('/actions', { action: 'rename', name })"
                        >
                            <Field class="max-w-sm min-w-0 flex-1 basis-52">
                                <FieldLabel for="workspace-name" text="Workspace name" />
                                <TextInput id="workspace-name" v-model="name" required :maxlength="120" />
                            </Field>
                            <Button :disabled="busy">Save name</Button>
                        </form>
                        <p v-else class="text-sm text-muted-foreground">
                            Only the workspace owner can rename this workspace.
                        </p>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent v-if="workspace.owner" value="members" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>Members</CardTitle
                        ><CardDescription>Manage people who have access to this workspace.</CardDescription></CardHeader
                    >
                    <CardContent>
                        <div class="rounded-md border">
                            <Table>
                                <TableHeader
                                    ><TableRow
                                        ><TableHead>Name</TableHead><TableHead>Role</TableHead
                                        ><TableHead class="w-12"
                                            ><span class="sr-only">Actions</span></TableHead
                                        ></TableRow
                                    ></TableHeader
                                >
                                <TableBody>
                                    <TableRow v-for="member in workspace.members" :key="member.user_id">
                                        <TableCell class="font-medium"
                                            >{{ member.name }}
                                            <span
                                                v-if="member.user_id === workspace.actor"
                                                class="text-muted-foreground"
                                                >(you)</span
                                            ></TableCell
                                        >
                                        <TableCell
                                            ><Badge variant="secondary" class="capitalize">{{
                                                member.role
                                            }}</Badge></TableCell
                                        >
                                        <TableCell>
                                            <DropdownMenu v-if="member.user_id !== workspace.actor">
                                                <DropdownMenuTrigger as-child
                                                    ><Button
                                                        variant="ghost"
                                                        size="icon-sm"
                                                        :aria-label="'Actions for ' + member.name"
                                                        ><Ellipsis /></Button
                                                ></DropdownMenuTrigger>
                                                <DropdownMenuContent align="end">
                                                    <DropdownMenuGroup>
                                                        <DropdownMenuItem
                                                            v-if="!workspace.personal"
                                                            @select="
                                                                ask(
                                                                    'Transfer ownership?',
                                                                    'This member will become the workspace owner and you will become a member.',
                                                                    { action: 'transfer', member_id: member.user_id },
                                                                )
                                                            "
                                                            >Transfer ownership</DropdownMenuItem
                                                        >
                                                        <DropdownMenuItem
                                                            variant="destructive"
                                                            @select="
                                                                ask(
                                                                    'Remove this member?',
                                                                    'They will lose access to this workspace.',
                                                                    { action: 'remove', member_id: member.user_id },
                                                                )
                                                            "
                                                            >Remove member</DropdownMenuItem
                                                        >
                                                    </DropdownMenuGroup>
                                                </DropdownMenuContent>
                                            </DropdownMenu>
                                        </TableCell>
                                    </TableRow>
                                </TableBody>
                            </Table>
                        </div>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent v-if="workspace.owner && !workspace.personal" value="invitations" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>Invitations</CardTitle
                        ><CardDescription
                            >Create a single-use link and share it with the invited person.</CardDescription
                        ></CardHeader
                    >
                    <CardContent class="flex flex-col gap-5">
                        <form
                            class="flex flex-wrap items-end gap-3"
                            @submit.prevent="submit('/invitations', { email })"
                        >
                            <Field class="max-w-sm min-w-0 flex-1 basis-52">
                                <FieldLabel for="invitation-email" text="Invite email" />
                                <TextInput
                                    id="invitation-email"
                                    v-model="email"
                                    type="email"
                                    required
                                    :maxlength="254"
                                />
                            </Field>
                            <Button :disabled="busy">Generate invitation link</Button>
                        </form>
                        <Field v-if="link" class="max-w-xl">
                            <FieldLabel for="invitation-link" text="Copy this link now." />
                            <TextInput
                                id="invitation-link"
                                :model-value="link"
                                readonly
                                @focus="($event.target as HTMLInputElement).select()"
                            />
                        </Field>
                        <div v-if="workspace.invitations.length" class="rounded-md border">
                            <Table>
                                <TableHeader
                                    ><TableRow
                                        ><TableHead>Email</TableHead><TableHead>Status</TableHead
                                        ><TableHead class="text-right">Actions</TableHead></TableRow
                                    ></TableHeader
                                >
                                <TableBody>
                                    <TableRow v-for="invitation in workspace.invitations" :key="invitation.id">
                                        <TableCell>{{ invitation.email }}</TableCell>
                                        <TableCell
                                            ><Badge variant="outline" class="capitalize">{{
                                                invitationState(invitation)
                                            }}</Badge></TableCell
                                        >
                                        <TableCell class="text-right"
                                            ><Button
                                                v-if="invitationState(invitation) === 'pending'"
                                                size="sm"
                                                variant="ghost"
                                                :disabled="busy"
                                                @click="
                                                    ask(
                                                        'Revoke invitation?',
                                                        'The invitation link will no longer work.',
                                                        { action: 'revoke', invitation_id: invitation.id },
                                                    )
                                                "
                                                >Revoke</Button
                                            ></TableCell
                                        >
                                    </TableRow>
                                </TableBody>
                            </Table>
                        </div>
                        <p v-else class="text-sm text-muted-foreground">No invitations yet.</p>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent value="danger" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>Leave or delete workspace</CardTitle
                        ><CardDescription
                            >Transfer ownership before leaving if members remain. An empty workspace is archived for 30
                            days.</CardDescription
                        ></CardHeader
                    >
                    <CardContent class="flex flex-wrap gap-2">
                        <Button
                            variant="outline"
                            :disabled="busy"
                            @click="
                                ask('Leave workspace?', 'You will lose access to this workspace.', { action: 'leave' })
                            "
                            >Leave workspace</Button
                        >
                        <Button
                            v-if="workspace.owner && workspace.members.length === 1"
                            variant="destructive"
                            :disabled="busy"
                            @click="
                                ask(
                                    'Permanently delete workspace?',
                                    'This cannot be undone. Enter your current password to confirm.',
                                    { action: 'delete' },
                                )
                            "
                            >Permanently delete workspace</Button
                        >
                    </CardContent>
                </Card>
            </TabsContent>
        </Tabs>
        <AlertDialog v-model:open="confirmOpen">
            <AlertDialogContent v-if="confirmation">
                <AlertDialogHeader
                    ><AlertDialogTitle>{{ confirmation.title }}</AlertDialogTitle
                    ><AlertDialogDescription>{{ confirmation.detail }}</AlertDialogDescription></AlertDialogHeader
                >
                <Field v-if="confirmation.data.action === 'delete'">
                    <FieldLabel for="delete-confirmation" text="Password confirmation" />
                    <TextInput
                        id="delete-confirmation"
                        v-model="password"
                        type="password"
                        autocomplete="current-password"
                        @keydown.enter.prevent="applyConfirmation"
                    />
                </Field>
                <Alert v-if="error" variant="destructive"><AlertDescription>{{ error }}</AlertDescription></Alert>
                <AlertDialogFooter
                    ><AlertDialogCancel
                        :disabled="busy"
                        @click="
                            password = '';
                            error = '';
                        "
                        >Cancel</AlertDialogCancel
                    ><Button :disabled="busy" @click="applyConfirmation">Confirm</Button></AlertDialogFooter
                >
            </AlertDialogContent>
        </AlertDialog>
    </WorkspaceShell>
</template>
