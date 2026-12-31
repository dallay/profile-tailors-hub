<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import { Ellipsis } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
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
import { workspaceRoleLabel } from '@/lib/workspace-roles';

const props = defineProps<{
    workspace: {
        id: string;
        name: string;
        owner: boolean;
        personal: boolean;
        actor: string;
        members: { user_id: string; name: string; role: string }[];
        invitations: { id: string; email: string; state: string; expires_at: number }[];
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
const { t } = useI18n();
const confirmation = ref<{ title: string; detail: string; data: FormData }>();
const confirmVariant = computed(() => (confirmation.value?.data.action === 'transfer' ? 'default' : 'destructive'));

function resetConfirmation() {
    password.value = '';
    error.value = '';
}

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
            success.value = t('workspaces.settings.updated');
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
        error.value = t('workspaces.settings.enterCurrentPassword');
        return;
    }
    void submit('/actions', data.action === 'delete' ? { ...data, password: password.value } : data);
}

function invitationState(invitation: { state: string; expires_at: number }) {
    return invitation.state === 'pending' && invitation.expires_at * 1000 <= Date.now() ? 'expired' : invitation.state;
}

function invitationLabel(invitation: { state: string; expires_at: number }) {
    const state = invitationState(invitation);
    const labels: Record<string, string> = {
        accepted: 'workspaces.invitations.accepted',
        expired: 'workspaces.invitations.expired',
        pending: 'workspaces.invitations.pending',
        revoked: 'workspaces.invitations.revoked',
    };
    const label = labels[state];
    return label ? t(label) : state;
}
</script>

<template>
    <WorkspaceShell :title="workspace.name" :section="t('workspaces.settings.title')">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div class="flex min-w-0 flex-col gap-1">
                <h1 class="text-2xl font-semibold break-words">{{ workspace.name }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{ workspace.personal ? t('workspaces.settings.personal') : t('workspaces.settings.team') }}
                    ·
                    {{ workspace.owner ? t('common.workspaceRoles.owner') : t('common.workspaceRoles.member') }}
                </p>
            </div>
            <Button as-child variant="outline"><Link href="/workspaces">{{ t('workspaces.all') }}</Link></Button>
        </div>

        <Alert v-if="error && !confirmOpen" variant="destructive"
            ><AlertDescription>{{ error }}</AlertDescription></Alert
        >
        <output v-if="success" class="text-sm text-muted-foreground">{{ success }}</output>
        <Tabs v-model="tab" class="flex flex-col items-start gap-4">
            <TabsList class="h-auto max-w-full flex-wrap justify-start" :aria-label="t('workspaces.settings.sections')">
                <TabsTrigger value="general">{{ t('workspaces.settings.tabs.general') }}</TabsTrigger>
                <TabsTrigger v-if="workspace.owner" value="members">{{
                    t('workspaces.settings.tabs.members')
                }}</TabsTrigger>
                <TabsTrigger v-if="workspace.owner && !workspace.personal" value="invitations">{{
                    t('workspaces.settings.tabs.invitations')
                }}</TabsTrigger>
                <TabsTrigger value="danger">{{ t('workspaces.settings.tabs.danger') }}</TabsTrigger>
            </TabsList>
            <TabsContent value="general" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>{{ t('workspaces.settings.details.title') }}</CardTitle
                        ><CardDescription>{{
                            t('workspaces.settings.details.description')
                        }}</CardDescription></CardHeader
                    >
                    <CardContent>
                        <form
                            v-if="workspace.owner"
                            class="flex flex-wrap items-end gap-3"
                            @submit.prevent="submit('/actions', { action: 'rename', name })"
                        >
                            <Field class="max-w-sm min-w-0 flex-1 basis-52">
                                <FieldLabel for="workspace-name" :text="t('workspaces.settings.details.name')" />
                                <TextInput id="workspace-name" v-model="name" required :maxlength="120" />
                            </Field>
                            <Button :disabled="busy">{{ t('workspaces.settings.details.saveName') }}</Button>
                        </form>
                        <p v-else class="text-sm text-muted-foreground">
                            {{ t('workspaces.settings.details.ownerOnly') }}
                        </p>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent v-if="workspace.owner" value="members" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>{{ t('workspaces.settings.tabs.members') }}</CardTitle
                        ><CardDescription>{{
                            t('workspaces.settings.members.description')
                        }}</CardDescription></CardHeader
                    >
                    <CardContent>
                        <div class="rounded-md border">
                            <Table>
                                <TableHeader
                                    ><TableRow
                                        ><TableHead>{{ t('workspaces.table.name') }}</TableHead
                                        ><TableHead>{{ t('workspaces.table.role') }}</TableHead
                                        ><TableHead class="w-12"
                                            ><span class="sr-only">{{ t('workspaces.table.actions') }}</span></TableHead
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
                                                >({{ t('workspaces.settings.members.you') }})</span
                                            ></TableCell
                                        >
                                        <TableCell
                                            ><Badge variant="secondary" class="capitalize">{{
                                                workspaceRoleLabel(member.role, t)
                                            }}</Badge></TableCell
                                        >
                                        <TableCell>
                                            <DropdownMenu v-if="member.user_id !== workspace.actor">
                                                <DropdownMenuTrigger as-child
                                                    ><Button
                                                        variant="ghost"
                                                        size="icon-sm"
                                                        :aria-label="
                                                            t('workspaces.table.actionsFor', { name: member.name })
                                                        "
                                                        ><Ellipsis /></Button
                                                ></DropdownMenuTrigger>
                                                <DropdownMenuContent align="end">
                                                    <DropdownMenuGroup>
                                                        <DropdownMenuItem
                                                            v-if="!workspace.personal"
                                                            @select="
                                                                ask(
                                                                    t('workspaces.settings.members.transferTitle'),
                                                                    t(
                                                                        'workspaces.settings.members.transferDescription',
                                                                    ),
                                                                    { action: 'transfer', member_id: member.user_id },
                                                                )
                                                            "
                                                            >{{
                                                                t('workspaces.settings.members.transfer')
                                                            }}</DropdownMenuItem
                                                        >
                                                        <DropdownMenuItem
                                                            variant="destructive"
                                                            @select="
                                                                ask(
                                                                    t('workspaces.settings.members.removeTitle'),
                                                                    t('workspaces.settings.members.removeDescription'),
                                                                    { action: 'remove', member_id: member.user_id },
                                                                )
                                                            "
                                                            >{{
                                                                t('workspaces.settings.members.remove')
                                                            }}</DropdownMenuItem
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
                        ><CardTitle>{{ t('workspaces.settings.tabs.invitations') }}</CardTitle
                        ><CardDescription>{{
                            t('workspaces.settings.invitations.description')
                        }}</CardDescription></CardHeader
                    >
                    <CardContent class="flex flex-col gap-5">
                        <form
                            class="flex flex-wrap items-end gap-3"
                            @submit.prevent="submit('/invitations', { email })"
                        >
                            <Field class="max-w-sm min-w-0 flex-1 basis-52">
                                <FieldLabel for="invitation-email" :text="t('workspaces.settings.invitations.email')" />
                                <TextInput
                                    id="invitation-email"
                                    v-model="email"
                                    type="email"
                                    required
                                    :maxlength="254"
                                />
                            </Field>
                            <Button :disabled="busy">{{ t('workspaces.settings.invitations.generate') }}</Button>
                        </form>
                        <Field v-if="link" class="max-w-xl">
                            <FieldLabel for="invitation-link" :text="t('workspaces.settings.invitations.copyLink')" />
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
                                        ><TableHead>{{ t('workspaces.settings.invitations.table.email') }}</TableHead
                                        ><TableHead>{{ t('workspaces.settings.invitations.table.status') }}</TableHead
                                        ><TableHead class="text-right">{{
                                            t('workspaces.table.actions')
                                        }}</TableHead></TableRow
                                    ></TableHeader
                                >
                                <TableBody>
                                    <TableRow v-for="invitation in workspace.invitations" :key="invitation.id">
                                        <TableCell>{{ invitation.email }}</TableCell>
                                        <TableCell
                                            ><Badge variant="outline" class="capitalize">{{
                                                invitationLabel(invitation)
                                            }}</Badge></TableCell
                                        >
                                        <TableCell class="text-right">
                                            <Button
                                                v-if="invitation.state === 'pending'"
                                                size="sm"
                                                variant="ghost"
                                                :disabled="busy"
                                                @click="
                                                    ask(
                                                        t('workspaces.settings.invitations.revokeTitle'),
                                                        t('workspaces.settings.invitations.revokeDescription'),
                                                        { action: 'revoke', invitation_id: invitation.id },
                                                    )
                                                "
                                            >
                                                {{ t('workspaces.settings.invitations.revoke') }}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                </TableBody>
                            </Table>
                        </div>
                        <p v-else class="text-sm text-muted-foreground">
                            {{ t('workspaces.settings.invitations.empty') }}
                        </p>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent value="danger" class="w-full">
                <Card>
                    <CardHeader
                        ><CardTitle>{{ t('workspaces.settings.danger.title') }}</CardTitle
                        ><CardDescription>{{
                            t('workspaces.settings.danger.description')
                        }}</CardDescription></CardHeader
                    >
                    <CardContent class="flex flex-wrap gap-2">
                        <Button
                            variant="outline"
                            :disabled="busy"
                            @click="
                                ask(
                                    t('workspaces.settings.danger.leaveTitle'),
                                    t('workspaces.settings.danger.leaveDescription'),
                                    { action: 'leave' },
                                )
                            "
                            >{{ t('workspaces.settings.danger.leave') }}</Button
                        >
                        <Button
                            v-if="workspace.owner && workspace.members.length === 1"
                            variant="destructive"
                            :disabled="busy"
                            @click="
                                ask(
                                    t('workspaces.settings.danger.deleteTitle'),
                                    t('workspaces.settings.danger.deleteDescription'),
                                    { action: 'delete' },
                                )
                            "
                            >{{ t('workspaces.settings.danger.delete') }}</Button
                        >
                    </CardContent>
                </Card>
            </TabsContent>
        </Tabs>
        <ConfirmActionDialog
            v-model:open="confirmOpen"
            :busy="busy"
            :cancel-label="t('common.confirm.cancel')"
            :confirm-label="t('common.confirm.confirm')"
            :confirm-variant="confirmVariant"
            :description="confirmation?.detail"
            :error="error"
            :title="confirmation?.title ?? ''"
            @cancel="resetConfirmation"
            @confirm="applyConfirmation"
        >
            <Field v-if="confirmation?.data.action === 'delete'">
                <FieldLabel for="delete-confirmation" :text="t('workspaces.settings.passwordConfirmation')" />
                <TextInput
                    id="delete-confirmation"
                    v-model="password"
                    type="password"
                    autocomplete="current-password"
                    @keydown.enter.prevent="applyConfirmation"
                />
            </Field>
        </ConfirmActionDialog>
    </WorkspaceShell>
</template>
