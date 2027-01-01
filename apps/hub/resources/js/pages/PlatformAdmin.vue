<script lang="ts" setup>
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { router } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { formatRequestError } from '@/lib/request-errors';
import { post } from '@/lib/workspace-requests';
import FeatureSwitches from '@/modules/platform-admin/presentation/components/FeatureSwitches.vue';
import {
    type FeatureAdministration,
    type SwitchChange,
    switchUrl,
    type WorkspaceSearch,
} from '@/modules/platform-admin/domain/feature-switches';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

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
    featureSwitches: FeatureAdministration;
    workspaceSearch: WorkspaceSearch | null;
    csrfToken: string;
}>();
const { t, locale } = useI18n();
const error = ref(''),
    busy = ref(false),
    tab = ref(props.workspaceSearch ? 'features' : 'waitlist');
const pendingDelete = ref<Entry | null>(null);
const pendingOff = ref<SwitchChange | null>(null);
const keptOn = computed(
    () => props.featureSwitches.features.find(({ name }) => name === pendingOff.value?.feature)?.enabledWorkspaces ?? 0,
);

async function change(entry: Entry, action: string) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        await post('/platform/waitlist/' + entry.id, { action }, props.csrfToken);
        router.reload({ only: ['waitlist', 'audit'] });
    } catch {
        error.value = t('platform-admin.updateError');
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

async function saveSwitch(change: SwitchChange) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        await post(switchUrl(change), { state: change.state }, props.csrfToken);
        // The shared `features` too: the administrator's own menu may have just changed.
        router.reload({ only: ['featureSwitches', 'workspaceSearch', 'features', 'audit'] });
    } catch (reason) {
        error.value = formatRequestError(reason, t).message;
    } finally {
        busy.value = false;
    }
}

/** Turning a product off for everyone reaches every workspace at once, so it asks first. */
function changeSwitch(change: SwitchChange) {
    if (change.state === 'disabled' && change.workspaceId === undefined) pendingOff.value = change;
    else void saveSwitch(change);
}

async function confirmOff() {
    if (!pendingOff.value) return;
    await saveSwitch(pendingOff.value);
    pendingOff.value = null;
}

function tabLabel(value: string) {
    const labels: Record<string, string> = {
        accounts: 'platform-admin.tabs.accounts',
        audit: 'platform-admin.tabs.audit',
        waitlist: 'platform-admin.tabs.waitlist',
        deliveries: 'platform-admin.tabs.deliveries',
        features: 'platform-admin.tabs.features',
    };
    const label = labels[value];
    return label ? t(label) : value;
}

function formatTime(value: number | null) {
    return value === null ? t('platform-admin.notRecorded') : new Date(value * 1000).toLocaleString(locale.value);
}

function statusLabel(value: string) {
    const labels: Record<string, string> = {
        invited: 'platform-admin.status.invited',
        waiting: 'platform-admin.status.waiting',
    };
    const label = labels[value];
    return label ? t(label) : value;
}
</script>
<template>
    <WorkspaceShell :title="t('platform-admin.title')">
        <div>
            <h1 class="text-2xl font-semibold">
                {{ t('platform-admin.title') }}
            </h1>
            <p class="text-sm text-muted-foreground">
                {{ t('platform-admin.description') }}
            </p>
        </div>
        <div class="flex flex-wrap gap-2">
            <Button
                v-for="item in ['waitlist', 'accounts', 'audit', 'deliveries', 'features']"
                :key="item"
                :variant="tab === item ? 'default' : 'outline'"
                @click="tab = item"
                >{{ tabLabel(item) }}
            </Button>
        </div>
        <p v-if="error" class="text-destructive" role="alert">{{ error }}</p>
        <div v-if="tab === 'waitlist'" class="divide-y rounded-lg border">
            <p v-if="!waitlist.length" class="p-6 text-muted-foreground">
                {{ t('platform-admin.waitlist.empty') }}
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
                        {{ t('platform-admin.waitlist.marketingRequest') }}
                        {{
                            entry.marketing_requested
                                ? t('platform-admin.waitlist.received')
                                : t('platform-admin.waitlist.notReceived')
                        }}
                        ·
                        {{ new Date(entry.requested_at * 1000).toLocaleDateString(locale) }}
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
                                ? t('platform-admin.waitlist.markInvited')
                                : t('platform-admin.waitlist.markWaiting')
                        }}
                    </Button>
                    <Button :disabled="busy" size="sm" variant="ghost" @click="pendingDelete = entry"
                        >{{ t('platform-admin.waitlist.delete') }}
                    </Button>
                </div>
            </div>
        </div>
        <div v-else-if="tab === 'accounts'" class="divide-y rounded-lg border">
            <div v-for="account in accounts" :key="account.id" class="p-4">
                <p class="font-medium">{{ account.name }}</p>
                <p class="break-all text-sm text-muted-foreground">
                    {{ account.email }} ·
                    {{
                        account.verified
                            ? t('platform-admin.accounts.verified')
                            : t('platform-admin.accounts.unverified')
                    }}{{ account.admin ? ' · ' + t('platform-admin.accounts.administrator') : '' }}
                </p>
            </div>
        </div>
        <div v-else-if="tab === 'audit'" class="divide-y rounded-lg border">
            <p v-if="!audit.length" class="p-6 text-muted-foreground">
                {{ t('platform-admin.audit.empty') }}
            </p>
            <div v-for="event in audit" :key="event.id" class="p-4 text-sm">
                {{ event.action }} · {{ new Date(event.occurred_at * 1000).toLocaleString(locale) }} ·
                {{ event.actor_id ?? 'CLI' }} · {{ event.subject_id }}
            </div>
        </div>
        <FeatureSwitches
            v-else-if="tab === 'features'"
            :administration="featureSwitches"
            :busy="busy"
            :found="workspaceSearch"
            @change="changeSwitch"
        />
        <section v-else-if="deliveryHealth" aria-labelledby="delivery-heading" class="space-y-4 rounded-lg border p-4">
            <div>
                <h2 id="delivery-heading" class="font-semibold">
                    {{ t('platform-admin.tabs.deliveries') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{ t('platform-admin.delivery.description') }}
                </p>
            </div>
            <dl class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                <div>
                    <dt>{{ t('platform-admin.delivery.pending') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.pending }}</dd>
                </div>
                <div>
                    <dt>{{ t('platform-admin.delivery.sending') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.sending }}</dd>
                </div>
                <div>
                    <dt>{{ t('platform-admin.delivery.staleSending') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.stale_sending }}</dd>
                </div>
                <div>
                    <dt>{{ t('platform-admin.delivery.uncertain') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.uncertain }}</dd>
                </div>
                <div>
                    <dt>{{ t('platform-admin.delivery.ambiguous') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.ambiguous }}</dd>
                </div>
                <div>
                    <dt>{{ t('platform-admin.delivery.failed') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.failed }}</dd>
                </div>
                <div>
                    <dt>{{ t('platform-admin.delivery.suppressed') }}</dt>
                    <dd class="font-semibold">{{ deliveryHealth.suppressed }}</dd>
                </div>
            </dl>
            <dl class="space-y-1 text-sm">
                <div>
                    <dt class="inline">{{ t('platform-admin.delivery.oldestUncertainClaim') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.oldest_uncertain_claimed_at) }}</dd>
                </div>
                <div>
                    <dt class="inline">{{ t('platform-admin.delivery.lastStarted') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.last_started_at) }}</dd>
                </div>
                <div>
                    <dt class="inline">{{ t('platform-admin.delivery.lastCompleted') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.last_succeeded_at) }}</dd>
                </div>
                <div>
                    <dt class="inline">{{ t('platform-admin.delivery.lastError') }}:</dt>
                    <dd class="inline">{{ formatTime(deliveryHealth.last_failed_at) }}</dd>
                </div>
            </dl>
            <p class="text-sm text-muted-foreground">
                {{ t('platform-admin.delivery.warning') }}
            </p>
        </section>
        <output v-else class="rounded-lg border p-4 text-sm text-muted-foreground">
            {{ t('platform-admin.delivery.unavailable') }}
        </output>
        <p v-if="tab === 'waitlist'" class="text-xs text-muted-foreground">
            {{ t('platform-admin.waitlist.limitNotice') }}
        </p>
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="t('common.confirm.platformAdmin.deleteWaitlistConfirm')"
            :description="t('common.confirm.platformAdmin.deleteWaitlistDescription')"
            :open="Boolean(pendingDelete)"
            :title="
                pendingDelete
                    ? t('common.confirm.platformAdmin.deleteWaitlistTitle', { email: pendingDelete.email })
                    : ''
            "
            confirm-variant="destructive"
            @cancel="pendingDelete = null"
            @confirm="confirmDelete"
            @update:open="(value) => !value && (pendingDelete = null)"
        />
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="t('platform-admin.features.confirmOff')"
            :description="t('platform-admin.features.confirmOffDescription', { count: keptOn })"
            :open="Boolean(pendingOff)"
            :title="
                pendingOff
                    ? t('platform-admin.features.confirmOffTitle', {
                          product: t(`common.navigation.products.${pendingOff.feature}`),
                      })
                    : ''
            "
            confirm-variant="destructive"
            @cancel="pendingOff = null"
            @confirm="confirmOff"
            @update:open="(value) => !value && (pendingOff = null)"
        />
    </WorkspaceShell>
</template>
