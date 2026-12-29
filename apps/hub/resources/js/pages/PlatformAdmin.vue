<script lang="ts" setup>
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { router } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { post } from '@/lib/workspace-requests';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { language, t } from '@/lib/locale';

type Entry = {
    id: string;
    email: string;
    locale: string;
    marketing_requested: boolean;
    requested_at: number;
    status: string;
};
type Account = { id: string; name: string; email: string; verified: boolean; admin: boolean };
type Audit = {
    id: string;
    actor_id: string | null;
    action: string;
    subject_id: string | null;
    occurred_at: number;
};
type DeliveryHealth = {
    pending: number;
    sending: number;
    stale_sending: number;
    uncertain: number;
    ambiguous: number;
    failed: number;
    suppressed: number;
    oldest_uncertain_claimed_at: number | null;
    last_started_at: number | null;
    last_succeeded_at: number | null;
    last_failed_at: number | null;
};
const props = defineProps<{
    waitlist: Entry[];
    accounts: Account[];
    audit: Audit[];
    deliveryHealth: DeliveryHealth | null;
    csrfToken: string;
}>();
const { t: tr } = useI18n();
const error = ref(''),
    busy = ref(false),
    tab = ref('waitlist');
const pendingDelete = ref<Entry | null>(null);

async function change(entry: Entry, action: string) {
    if (busy.value) return;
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

async function confirmDelete() {
    const entry = pendingDelete.value;
    if (!entry || busy.value) return;
    await change(entry, 'delete');
    pendingDelete.value = null;
}

function tabLabel(value: string) {
    const labels: Record<string, [string, string]> = {
        accounts: ['Accounts', 'Cuentas'],
        audit: ['Audit', 'Auditoría'],
        waitlist: ['Waitlist', 'Lista de espera'],
        deliveries: ['Newsletter delivery', 'Envíos de newsletters'],
    };
    const label = labels[value];
    return label ? t(...label) : value;
}

function formatTime(value: number | null) {
    return value === null ? t('Not recorded', 'Sin registro') : new Date(value * 1000).toLocaleString(language.value);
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
            <h1 class="text-2xl font-semibold">
                {{ t('Platform administration', 'Administración de plataforma') }}
            </h1>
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
                v-for="item in ['waitlist', 'accounts', 'audit', 'deliveries']"
                :key="item"
                :variant="tab === item ? 'default' : 'outline'"
                @click="tab = item"
                >{{ tabLabel(item) }}
            </Button>
        </div>
        <p v-if="error" class="text-destructive" role="alert">{{ error }}</p>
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
                        {{ statusLabel(entry.status) }} · {{ entry.locale }} ·
                        {{ t('marketing request', 'solicitud de marketing') }}
                        {{ entry.marketing_requested ? t('received', 'recibida') : t('not received', 'no recibida') }}
                        ·
                        {{ new Date(entry.requested_at * 1000).toLocaleDateString(language) }}
                    </p>
                </div>
                <div class="flex gap-2">
                    <Button
                        :disabled="busy"
                        size="sm"
                        variant="outline"
                        @click="change(entry, entry.status === 'waiting' ? 'invited' : 'waiting')"
                        >{{
                            entry.status === 'waiting'
                                ? t('Mark invited', 'Marcar como invitado')
                                : t('Mark waiting', 'Marcar en espera')
                        }}
                    </Button>
                    <Button :disabled="busy" size="sm" variant="ghost" @click="pendingDelete = entry"
                        >{{ t('Delete', 'Eliminar') }}
                    </Button>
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
        <div v-else-if="tab === 'audit'" class="divide-y rounded-lg border">
            <p v-if="!audit.length" class="p-6 text-muted-foreground">
                {{ t('No activity yet.', 'Todavía no hay actividad.') }}
            </p>
            <div v-for="event in audit" :key="event.id" class="p-4 text-sm">
                {{ event.action }} · {{ new Date(event.occurred_at * 1000).toLocaleString() }} ·
                {{ event.actor_id ?? 'CLI' }} · {{ event.subject_id }}
            </div>
        </div>
        <section v-else-if="deliveryHealth" aria-labelledby="delivery-heading" class="space-y-4 rounded-lg border p-4">
            <div>
                <h2 id="delivery-heading" class="font-semibold">
                    {{ t('Newsletter delivery', 'Envíos de newsletters') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Current delivery states across all workspaces. Refresh to update.',
                            'Estados actuales de envío de todos los espacios. Actualiza para ver los cambios.',
                        )
                    }}
                </p>
            </div>
            <dl class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                <div>
                    <dt>{{ t('Pending', 'Pendientes') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.pending }}</dd>
                </div>
                <div>
                    <dt>{{ t('Sending', 'Enviando') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.sending }}</dd>
                </div>
                <div>
                    <dt>{{ t('Sending over 5 minutes', 'Enviando más de 5 minutos') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.stale_sending }}</dd>
                </div>
                <div>
                    <dt>{{ t('Uncertain', 'Inciertos') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.uncertain }}</dd>
                </div>
                <div>
                    <dt>{{ t('Ambiguous matches', 'Coincidencias ambiguas') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.ambiguous }}</dd>
                </div>
                <div>
                    <dt>{{ t('Failed', 'Fallidos') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.failed }}</dd>
                </div>
                <div>
                    <dt>{{ t('Suppressed', 'Suprimidos') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.suppressed }}</dd>
                </div>
            </dl>
            <dl class="space-y-1 text-sm">
                <div>
                    <dt class="inline">{{ t('Oldest uncertain claim', 'Envío incierto más antiguo') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.oldest_uncertain_claimed_at) }}</dd>
                </div>
                <div>
                    <dt class="inline">{{ t('Last dispatch started', 'Último despacho iniciado') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.last_started_at) }}</dd>
                </div>
                <div>
                    <dt class="inline">{{ t('Last dispatch completed', 'Último despacho completado') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.last_succeeded_at) }}</dd>
                </div>
                <div>
                    <dt class="inline">{{ t('Last dispatch error', 'Último error de despacho') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.last_failed_at) }}</dd>
                </div>
            </dl>
            <p class="text-sm text-muted-foreground">
                {{
                    t(
                        'A completed dispatch does not mean every message was delivered. Never automatically resend an uncertain delivery.',
                        'Un despacho completado no significa que se hayan entregado todos los mensajes. No reenvíes automáticamente una entrega incierta.',
                    )
                }}
            </p>
        </section>
        <output v-else class="rounded-lg border p-4 text-sm text-muted-foreground">
            {{
                t(
                    'Newsletter delivery health is temporarily unavailable.',
                    'La salud de los envíos no está disponible temporalmente.',
                )
            }}
        </output>
        <p v-if="tab === 'waitlist'" class="text-xs text-muted-foreground">
            {{
                t(
                    'Showing the latest 200 records. Marking invited does not send an invitation.',
                    'Se muestran los últimos 200 registros. Marcar como invitado no envía una invitación.',
                )
            }}
        </p>
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="tr('common.confirm.platformAdmin.deleteWaitlistConfirm')"
            :description="tr('common.confirm.platformAdmin.deleteWaitlistDescription')"
            :open="Boolean(pendingDelete)"
            :title="
                pendingDelete
                    ? tr('common.confirm.platformAdmin.deleteWaitlistTitle', { email: pendingDelete.email })
                    : ''
            "
            confirm-variant="destructive"
            @cancel="pendingDelete = null"
            @confirm="confirmDelete"
            @update:open="(value) => !value && (pendingDelete = null)"
        />
    </WorkspaceShell>
</template>
