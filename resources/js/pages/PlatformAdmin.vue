<script setup lang="ts">
import { ref } from 'vue';
import { router } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { post } from '@/lib/workspace-requests';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { language, t } from '@/lib/locale';
type Entry = {
    id: number;
    email: string;
    locale: string;
    marketing_consent: boolean;
    consented_at: number;
    status: string;
};
type Account = { id: number; name: string; email: string; verified: boolean; admin: boolean };
type Audit = { id: number; actor_id: number | null; action: string; subject_id: number | null; occurred_at: number };
const props = defineProps<{ waitlist: Entry[]; accounts: Account[]; audit: Audit[]; csrfToken: string }>();
const error = ref(''),
    busy = ref(false),
    tab = ref('waitlist');
async function change(entry: Entry, action: string) {
    if (busy.value) return;
    if (
        action === 'delete' &&
        !window.confirm(
            t(
                'Delete this waitlist entry and its consent record?',
                '¿Eliminar esta solicitud y su registro de consentimiento?',
            ),
        )
    )
        return;
    busy.value = true;
    error.value = '';
    try {
        await post('/platform/waitlist/' + entry.id, { action }, props.csrfToken);
        router.reload({ only: ['waitlist', 'audit'] });
    } catch {
        error.value = t(
            'Could not update the entry. Refresh and try again.',
            'No se pudo actualizar la solicitud. Actualiza e inténtalo de nuevo.',
        );
    } finally {
        busy.value = false;
    }
}

function tabLabel(value: string) {
    const labels: Record<string, [string, string]> = {
        accounts: ['Accounts', 'Cuentas'],
        audit: ['Audit', 'Auditoría'],
        waitlist: ['Waitlist', 'Lista de espera'],
    };
    const label = labels[value];
    return label ? t(...label) : value;
}

function statusLabel(value: string) {
    const labels: Record<string, [string, string]> = {
        invited: ['Invited', 'Invitado'],
        waiting: ['Waiting', 'En espera'],
    };
    const label = labels[value];
    return label ? t(...label) : value;
}
</script>
<template>
    <WorkspaceShell :title="t('Platform administration', 'Administración de plataforma')">
        <div>
            <h1 class="text-2xl font-semibold">{{ t('Platform administration', 'Administración de plataforma') }}</h1>
            <p class="text-sm text-muted-foreground">
                {{
                    t(
                        'Review early access, accounts and operator activity.',
                        'Revisa el acceso anticipado, las cuentas y la actividad de operadores.',
                    )
                }}
            </p>
        </div>
        <div class="flex flex-wrap gap-2">
            <Button
                v-for="item in ['waitlist', 'accounts', 'audit']"
                :key="item"
                :variant="tab === item ? 'default' : 'outline'"
                @click="tab = item"
                >{{ tabLabel(item) }}</Button
            >
        </div>
        <p v-if="error" role="alert" class="text-destructive">{{ error }}</p>
        <div v-if="tab === 'waitlist'" class="divide-y rounded-lg border">
            <p v-if="!waitlist.length" class="p-6 text-muted-foreground">
                {{ t('No waitlist entries yet.', 'Todavía no hay solicitudes.') }}
            </p>
            <div
                v-for="entry in waitlist"
                :key="entry.id"
                class="flex flex-wrap items-center justify-between gap-3 p-4"
            >
                <div class="min-w-0">
                    <p class="break-all font-medium">{{ entry.email }}</p>
                    <p class="text-sm text-muted-foreground">
                        {{ statusLabel(entry.status) }} · {{ entry.locale }} · {{ t('marketing', 'marketing') }}
                        {{ entry.marketing_consent ? t('allowed', 'permitido') : t('not allowed', 'no permitido') }} ·
                        {{ new Date(entry.consented_at * 1000).toLocaleDateString(language) }}
                    </p>
                </div>
                <div class="flex gap-2">
                    <Button
                        size="sm"
                        variant="outline"
                        :disabled="busy"
                        @click="change(entry, entry.status === 'waiting' ? 'invited' : 'waiting')"
                        >{{
                            entry.status === 'waiting'
                                ? t('Mark invited', 'Marcar como invitado')
                                : t('Mark waiting', 'Marcar en espera')
                        }}</Button
                    ><Button size="sm" variant="ghost" :disabled="busy" @click="change(entry, 'delete')">{{
                        t('Delete', 'Eliminar')
                    }}</Button>
                </div>
            </div>
        </div>
        <div v-else-if="tab === 'accounts'" class="divide-y rounded-lg border">
            <div v-for="account in accounts" :key="account.id" class="p-4">
                <p class="font-medium">{{ account.name }}</p>
                <p class="break-all text-sm text-muted-foreground">
                    {{ account.email }} ·
                    {{ account.verified ? t('verified', 'verificado') : t('unverified', 'sin verificar')
                    }}{{ account.admin ? ' · ' + t('platform administrator', 'administrador de plataforma') : '' }}
                </p>
            </div>
        </div>
        <div v-else class="divide-y rounded-lg border">
            <p v-if="!audit.length" class="p-6 text-muted-foreground">
                {{ t('No activity yet.', 'Todavía no hay actividad.') }}
            </p>
            <div v-for="event in audit" :key="event.id" class="p-4 text-sm">
                {{ event.action }} · {{ new Date(event.occurred_at * 1000).toLocaleString() }} ·
                {{ event.actor_id ?? 'CLI' }} · {{ event.subject_id }}
            </div>
        </div>
        <p class="text-xs text-muted-foreground">
            {{
                t(
                    'Showing the latest 200 records. Marking invited does not send an invitation.',
                    'Se muestran los últimos 200 registros. Marcar como invitado no envía una invitación.',
                )
            }}
        </p>
    </WorkspaceShell>
</template>
