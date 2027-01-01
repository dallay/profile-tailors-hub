<script lang="ts" setup>
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Link } from '@inertiajs/vue3';
import { EllipsisVertical, Plus, Settings } from '@lucide/vue';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import ChannelAvatar from '@/modules/social/presentation/components/ChannelAvatar.vue';
import { useChannelConnection } from '@/modules/social/application/useChannelConnection';
import { useProfileRefresh } from '@/modules/social/application/useProfileRefresh';
import type { ChannelAccount } from '@/modules/social/domain/account-shares';
import {
    channelDisplayName,
    channelNetworks,
    connectableNetworks,
    type ChannelMap,
    type PublishingChannelKey,
} from '@/modules/social/domain/composer';

const props = defineProps<{
    accounts: ChannelAccount[];
    channels: ChannelMap;
    workspaceId: string;
    csrf: string;
}>();
const { t } = useI18n();
const reportPicture = useProfileRefresh(
    () => props.workspaceId,
    () => props.csrf,
);
const { busy, error, connect, disconnect } = useChannelConnection({
    workspaceId: () => props.workspaceId,
    channels: () => props.channels,
    csrf: () => props.csrf,
});

/** Every account the reader can post through here: their own first, then the workspace's shared ones. */
const rows = computed(() =>
    props.accounts
        .filter((account) => channelNetworks(props.channels).includes(account.provider as PublishingChannelKey))
        .map((account) => ({
            account,
            network: account.provider as PublishingChannelKey,
            name: account.displayName || channelDisplayName(account.provider as PublishingChannelKey),
        }))
        .sort((left, right) => Number(right.account.mine) - Number(left.account.mine)),
);
/** Networks the platform has set up; one it adds shows up here with nothing else to change. */
const offered = computed(() =>
    channelNetworks(props.channels).filter((network) => props.channels[network].driver !== 'disabled'),
);
const unconnected = computed(() => connectableNetworks(props.channels));

function scheduleHref(network: PublishingChannelKey) {
    return `/w/${props.workspaceId}/publishing?view=preferences&network=${network}`;
}

const pendingDisconnect = ref<PublishingChannelKey | null>(null);

async function confirmDisconnect() {
    const network = pendingDisconnect.value;
    if (!network || busy.value) return;
    try {
        await disconnect(network);
    } finally {
        pendingDisconnect.value = null;
    }
}
</script>

<template>
    <section aria-labelledby="channel-settings-title" class="mx-auto grid w-full max-w-3xl gap-6">
        <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
                <h2 id="channel-settings-title" class="text-lg font-semibold">
                    {{ t('social.channelSettings.title') }}
                </h2>
                <p class="text-sm text-muted-foreground">{{ t('social.channelSettings.description') }}</p>
            </div>
            <DropdownMenu>
                <DropdownMenuTrigger as-child>
                    <Button :disabled="busy || !offered.length">
                        <Plus data-icon="inline-start" />
                        {{ t('social.channelSettings.connect') }}
                    </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                    <DropdownMenuLabel>{{ t('social.channels.connect') }}</DropdownMenuLabel>
                    <DropdownMenuItem v-for="network in offered" :key="network" @select="connect(network)">
                        <SocialProviderIcon :provider="network" class="size-4" />
                        {{ channelDisplayName(network) }}
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>

        <Alert v-if="error" variant="destructive">
            <AlertDescription>{{ error }}</AlertDescription>
        </Alert>

        <div class="grid gap-2">
            <h3 class="text-sm font-medium">
                {{ t('social.channelSettings.connected', { count: rows.length }, rows.length) }}
            </h3>
            <p
                v-if="!rows.length"
                class="rounded-xl border border-dashed p-6 text-center text-sm text-muted-foreground"
            >
                {{ t('social.channelSettings.empty') }}
            </p>
            <ul v-else class="divide-y overflow-hidden rounded-xl border bg-card">
                <li v-for="row in rows" :key="row.account.id" class="flex items-center gap-3 px-4 py-3">
                    <ChannelAvatar
                        :avatar-url="row.account.avatarUrl"
                        @failed="reportPicture(row.account.id)"
                        :name="row.name"
                        :network="row.network"
                        size="md"
                    />
                    <div class="min-w-0 flex-1">
                        <p class="truncate font-medium">{{ row.name }}</p>
                        <p class="truncate text-sm text-muted-foreground">
                            {{ t('social.channelSettings.profile', { network: channelDisplayName(row.network) }) }}
                            <template v-if="!row.account.mine"> · {{ t('social.channelSettings.shared') }}</template>
                        </p>
                    </div>
                    <Badge v-if="row.account.health === 'needs_reconnect'" variant="destructive">
                        {{ t('social.channels.reconnect') }}
                    </Badge>
                    <!-- Schedule and connection actions act on the reader's own private profile; a shared
                         account is managed in Preferences, account by account. -->
                    <template v-if="row.account.mine && row.account.visibility === 'private'">
                        <Button
                            :aria-label="t('social.channelSettings.schedule', { name: row.name })"
                            as-child
                            size="icon-sm"
                            variant="ghost"
                        >
                            <Link :href="scheduleHref(row.network)"><Settings /></Link>
                        </Button>
                        <DropdownMenu>
                            <DropdownMenuTrigger as-child>
                                <Button
                                    :aria-label="t('social.channelSettings.actions', { name: row.name })"
                                    size="icon-sm"
                                    variant="ghost"
                                >
                                    <EllipsisVertical />
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end">
                                <DropdownMenuItem as-child>
                                    <Link :href="scheduleHref(row.network)">{{
                                        t('social.channelSettings.postingSchedule')
                                    }}</Link>
                                </DropdownMenuItem>
                                <DropdownMenuItem :disabled="busy" @select="connect(row.network)">
                                    {{ t('social.channels.reconnect') }}
                                </DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem
                                    :disabled="busy"
                                    variant="destructive"
                                    @select="pendingDisconnect = row.network"
                                >
                                    {{ t('social.page.disconnect') }}
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </template>
                </li>
            </ul>
        </div>

        <div v-if="unconnected.length" class="grid gap-2">
            <h3 class="text-sm font-medium">{{ t('social.channelSettings.available') }}</h3>
            <ul class="divide-y overflow-hidden rounded-xl border bg-card">
                <li v-for="network in unconnected" :key="network" class="flex items-center gap-3 px-4 py-3">
                    <span class="grid size-10 place-items-center rounded-full border bg-background">
                        <SocialProviderIcon :provider="network" class="size-5" />
                    </span>
                    <p class="min-w-0 flex-1 font-medium">{{ channelDisplayName(network) }}</p>
                    <Button :disabled="busy" size="sm" variant="outline" @click="connect(network)">
                        {{ t('social.channels.connectNetwork', { network: channelDisplayName(network) }) }}
                    </Button>
                </li>
            </ul>
        </div>

        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="t('common.confirm.publishing.disconnectConfirm')"
            :description="t('common.confirm.publishing.disconnectDescription')"
            :open="Boolean(pendingDisconnect)"
            :title="
                pendingDisconnect
                    ? t('common.confirm.publishing.disconnectTitle', { channel: channelDisplayName(pendingDisconnect) })
                    : ''
            "
            confirm-variant="destructive"
            @cancel="pendingDisconnect = null"
            @confirm="confirmDisconnect"
            @update:open="(value) => !value && (pendingDisconnect = null)"
        />
    </section>
</template>
