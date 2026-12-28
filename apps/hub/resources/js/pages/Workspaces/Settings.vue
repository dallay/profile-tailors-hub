<script lang="ts" setup>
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
import { t } from '@/lib/locale';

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
            success.value = t('Workspace updated.', 'Espacio de trabajo actualizado.');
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
        error.value = t('Enter your current password.', 'Escribe tu contraseña actual.');
        return;
    }
    void submit('/actions', data.action === 'delete' ? { ...data, password: password.value } : data);
}

function invitationState(invitation: { state: string; expires_at: number }) {
    return invitation.state === 'pending' && invitation.expires_at * 1000 <= Date.now() ? 'expired' : invitation.state;
}

function roleLabel(role: string) {
    return role === 'owner' ? t('owner', 'propietario') : t('member', 'miembro');
}

function invitationLabel(invitation: { state: string; expires_at: number }) {
    const state = invitationState(invitation);
    const labels: Record<string, [string, string]> = {
        accepted: ['Accepted', 'Aceptada'],
        expired: ['Expired', 'Vencida'],
        pending: ['Pending', 'Pendiente'],
        revoked: ['Revoked', 'Revocada'],
    };
    const label = labels[state];
    return label ? t(...label) : state;
}
</script>

<template>
    <WorkspaceShell :section="t('Workspace settings', 'Configuración del espacio')" :title="workspace.name">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div class="flex min-w-0 flex-col gap-1">
                <h1 class="text-2xl font-semibold break-words">{{ workspace.name }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{
                        workspace.personal
                            ? t('Personal workspace', 'Espacio personal')
                            : t('Team workspace', 'Espacio de equipo')
                    }}
                    ·
                    {{ workspace.owner ? t('Owner', 'Propietario') : t('Member', 'Miembro') }}
                </p>
            </div>
            <Button as-child variant="outline">
                <Link href="/workspaces">{{ t('All workspaces', 'Todos los espacios') }}</Link>
            </Button>
        </div>

        <Alert v-if="error && !confirmOpen" variant="destructive">
            <AlertDescription>{{ error }}</AlertDescription>
        </Alert>
        <output v-if="success" class="text-sm text-muted-foreground">{{ success }}</output>
        <Tabs v-model="tab" class="flex flex-col items-start gap-4">
            <TabsList
                :aria-label="t('Workspace settings sections', 'Secciones de configuración del espacio')"
                class="h-auto max-w-full flex-wrap justify-start"
            >
                <TabsTrigger value="general">{{ t('General', 'General') }}</TabsTrigger>
                <TabsTrigger v-if="workspace.owner" value="members">{{ t('Members', 'Miembros') }}</TabsTrigger>
                <TabsTrigger v-if="workspace.owner && !workspace.personal" value="invitations"
                    >{{ t('Invitations', 'Invitaciones') }}
                </TabsTrigger>
                <TabsTrigger value="danger">{{ t('Danger zone', 'Zona de riesgo') }}</TabsTrigger>
            </TabsList>
            <TabsContent class="w-full" value="general">
                <Card>
                    <CardHeader>
                        <CardTitle>{{ t('Workspace details', 'Detalles del espacio') }} </CardTitle>
                        <CardDescription
                            >{{
                                t(
                                    'Manage the name displayed to workspace members.',
                                    'Administra el nombre que ven los miembros del espacio.',
                                )
                            }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form
                            v-if="workspace.owner"
                            class="flex flex-wrap items-end gap-3"
                            @submit.prevent="submit('/actions', { action: 'rename', name })"
                        >
                            <Field class="max-w-sm min-w-0 flex-1 basis-52">
                                <FieldLabel :text="t('Workspace name', 'Nombre del espacio')" for="workspace-name" />
                                <TextInput id="workspace-name" v-model="name" :maxlength="120" required />
                            </Field>
                            <Button :disabled="busy">{{ t('Save name', 'Guardar nombre') }}</Button>
                        </form>
                        <p v-else class="text-sm text-muted-foreground">
                            {{
                                t(
                                    'Only the workspace owner can rename this workspace.',
                                    'Solo el propietario puede cambiar el nombre de este espacio.',
                                )
                            }}
                        </p>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent v-if="workspace.owner" class="w-full" value="members">
                <Card>
                    <CardHeader>
                        <CardTitle>{{ t('Members', 'Miembros') }} </CardTitle>
                        <CardDescription
                            >{{
                                t(
                                    'Manage people who have access to this workspace.',
                                    'Administra quién tiene acceso a este espacio.',
                                )
                            }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <div class="rounded-md border">
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>{{ t('Name', 'Nombre') }} </TableHead>
                                        <TableHead>{{ t('Role', 'Rol') }} </TableHead>
                                        <TableHead class="w-12"
                                            ><span class="sr-only">{{ t('Actions', 'Acciones') }}</span></TableHead
                                        >
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    <TableRow v-for="member in workspace.members" :key="member.user_id">
                                        <TableCell class="font-medium"
                                            >{{ member.name }}
                                            <span
                                                v-if="member.user_id === workspace.actor"
                                                class="text-muted-foreground"
                                                >({{ t('you', 'tú') }})</span
                                            ></TableCell
                                        >
                                        <TableCell>
                                            <Badge class="capitalize" variant="secondary"
                                                >{{ roleLabel(member.role) }}
                                            </Badge>
                                        </TableCell>
                                        <TableCell>
                                            <DropdownMenu v-if="member.user_id !== workspace.actor">
                                                <DropdownMenuTrigger as-child>
                                                    <Button
                                                        :aria-label="t('Actions for ', 'Acciones para ') + member.name"
                                                        size="icon-sm"
                                                        variant="ghost"
                                                    >
                                                        <Ellipsis />
                                                    </Button>
                                                </DropdownMenuTrigger>
                                                <DropdownMenuContent align="end">
                                                    <DropdownMenuGroup>
                                                        <DropdownMenuItem
                                                            v-if="!workspace.personal"
                                                            @select="
                                                                ask(
                                                                    t(
                                                                        'Transfer ownership?',
                                                                        '¿Transferir la propiedad?',
                                                                    ),
                                                                    t(
                                                                        'This member will become the workspace owner and you will become a member.',
                                                                        'Esta persona será propietaria y tú pasarás a ser miembro.',
                                                                    ),
                                                                    { action: 'transfer', member_id: member.user_id },
                                                                )
                                                            "
                                                            >{{ t('Transfer ownership', 'Transferir propiedad') }}
                                                        </DropdownMenuItem>
                                                        <DropdownMenuItem
                                                            variant="destructive"
                                                            @select="
                                                                ask(
                                                                    t('Remove this member?', '¿Quitar a este miembro?'),
                                                                    t(
                                                                        'They will lose access to this workspace.',
                                                                        'Perderá el acceso a este espacio.',
                                                                    ),
                                                                    { action: 'remove', member_id: member.user_id },
                                                                )
                                                            "
                                                            >{{ t('Remove member', 'Quitar miembro') }}
                                                        </DropdownMenuItem>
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
            <TabsContent v-if="workspace.owner && !workspace.personal" class="w-full" value="invitations">
                <Card>
                    <CardHeader>
                        <CardTitle>{{ t('Invitations', 'Invitaciones') }} </CardTitle>
                        <CardDescription
                            >{{
                                t(
                                    'Create a single-use link and share it with the invited person.',
                                    'Crea un enlace de un solo uso y compártelo con la persona invitada.',
                                )
                            }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent class="flex flex-col gap-5">
                        <form
                            class="flex flex-wrap items-end gap-3"
                            @submit.prevent="submit('/invitations', { email })"
                        >
                            <Field class="max-w-sm min-w-0 flex-1 basis-52">
                                <FieldLabel :text="t('Invite email', 'Correo de invitación')" for="invitation-email" />
                                <TextInput
                                    id="invitation-email"
                                    v-model="email"
                                    :maxlength="254"
                                    required
                                    type="email"
                                />
                            </Field>
                            <Button :disabled="busy"
                                >{{ t('Generate invitation link', 'Generar enlace de invitación') }}
                            </Button>
                        </form>
                        <Field v-if="link" class="max-w-xl">
                            <FieldLabel
                                :text="t('Copy this link now.', 'Copia este enlace ahora.')"
                                for="invitation-link"
                            />
                            <TextInput
                                id="invitation-link"
                                :model-value="link"
                                readonly
                                @focus="($event.target as HTMLInputElement).select()"
                            />
                        </Field>
                        <div v-if="workspace.invitations.length" class="rounded-md border">
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>{{ t('Email', 'Correo electrónico') }} </TableHead>
                                        <TableHead>{{ t('Status', 'Estado') }} </TableHead>
                                        <TableHead class="text-right">{{ t('Actions', 'Acciones') }} </TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    <TableRow v-for="invitation in workspace.invitations" :key="invitation.id">
                                        <TableCell>{{ invitation.email }}</TableCell>
                                        <TableCell>
                                            <Badge class="capitalize" variant="outline"
                                                >{{ invitationLabel(invitation) }}
                                            </Badge>
                                        </TableCell>
                                        <TableCell class="text-right">
                                            <Button
                                                v-if="invitation.state === 'pending'"
                                                :disabled="busy"
                                                size="sm"
                                                variant="ghost"
                                                @click="
                                                    ask(
                                                        t('Revoke invitation?', '¿Revocar la invitación?'),
                                                        t(
                                                            'The invitation link will no longer work.',
                                                            'El enlace de invitación dejará de funcionar.',
                                                        ),
                                                        { action: 'revoke', invitation_id: invitation.id },
                                                    )
                                                "
                                                >{{ t('Revoke', 'Revocar') }}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                </TableBody>
                            </Table>
                        </div>
                        <p v-else class="text-sm text-muted-foreground">
                            {{ t('No invitations yet.', 'Todavía no hay invitaciones.') }}
                        </p>
                    </CardContent>
                </Card>
            </TabsContent>
            <TabsContent class="w-full" value="danger">
                <Card>
                    <CardHeader>
                        <CardTitle>{{ t('Leave or delete workspace', 'Salir o eliminar el espacio') }} </CardTitle>
                        <CardDescription
                            >{{
                                t(
                                    'Transfer ownership before leaving if members remain. An empty workspace is archived for 30 days.',
                                    'Transfiere la propiedad antes de salir si quedan miembros. Un espacio vacío se archiva durante 30 días.',
                                )
                            }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent class="flex flex-wrap gap-2">
                        <Button
                            :disabled="busy"
                            variant="outline"
                            @click="
                                ask(
                                    t('Leave workspace?', '¿Salir del espacio?'),
                                    t('You will lose access to this workspace.', 'Perderás el acceso a este espacio.'),
                                    { action: 'leave' },
                                )
                            "
                            >{{ t('Leave workspace', 'Salir del espacio') }}
                        </Button>
                        <Button
                            v-if="workspace.owner && workspace.members.length === 1"
                            :disabled="busy"
                            variant="destructive"
                            @click="
                                ask(
                                    t('Permanently delete workspace?', '¿Eliminar el espacio permanentemente?'),
                                    t(
                                        'This cannot be undone. Enter your current password to confirm.',
                                        'Esta acción no se puede deshacer. Escribe tu contraseña actual para confirmar.',
                                    ),
                                    { action: 'delete' },
                                )
                            "
                            >{{ t('Permanently delete workspace', 'Eliminar el espacio permanentemente') }}
                        </Button>
                    </CardContent>
                </Card>
            </TabsContent>
        </Tabs>
        <AlertDialog v-model:open="confirmOpen">
            <AlertDialogContent v-if="confirmation">
                <AlertDialogHeader>
                    <AlertDialogTitle>{{ confirmation.title }} </AlertDialogTitle>
                    <AlertDialogDescription>{{ confirmation.detail }}</AlertDialogDescription>
                </AlertDialogHeader>
                <Field v-if="confirmation.data.action === 'delete'">
                    <FieldLabel
                        :text="t('Password confirmation', 'Confirmación de contraseña')"
                        for="delete-confirmation"
                    />
                    <TextInput
                        id="delete-confirmation"
                        v-model="password"
                        autocomplete="current-password"
                        type="password"
                        @keydown.enter.prevent="applyConfirmation"
                    />
                </Field>
                <Alert v-if="error" variant="destructive">
                    <AlertDescription>{{ error }}</AlertDescription>
                </Alert>
                <AlertDialogFooter>
                    <AlertDialogCancel
                        :disabled="busy"
                        @click="
                            password = '';
                            error = '';
                        "
                        >{{ t('Cancel', 'Cancelar') }}
                    </AlertDialogCancel>
                    <Button :disabled="busy" @click="applyConfirmation">{{ t('Confirm', 'Confirmar') }} </Button>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    </WorkspaceShell>
</template>
