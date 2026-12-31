<script lang="ts" setup>
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Link } from '@inertiajs/vue3';
import { Plus, Settings } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import ChannelAvatar from '@/features/social/components/ChannelAvatar.vue';
import { useChannelConnection } from '@/features/social/composables/useChannelConnection';
import { useProfileRefresh } from '@/features/social/composables/useProfileRefresh';
import { channelAccount, type ChannelAccount } from '@/features/social/domain/account-shares';
import {
    channelDisplayName,
    connectableNetworks,
    type ChannelMap,
    type PublishingChannelKey,
} from '@/features/social/domain/composer';
import { isContextItemActive, type NavigationItem } from '@/lib/application-navigation';

const props = defineProps<{
    accounts: ChannelAccount[];
    /** The networks the server offers, connected or not, with what connecting each one needs. */
    channels: Partial<ChannelMap>;
    networks: PublishingChannelKey[];
    url: string;
    workspaceId: string;
    csrf: string;
}>();
const emit = defineEmits<{ navigate: [] }>();
const { t } = useI18n();
const { busy, error, connect } = useChannelConnection({
    workspaceId: () => props.workspaceId,
    channels: () => props.channels,
    csrf: () => props.csrf,
});

const reportPicture = useProfileRefresh(
    () => props.workspaceId,
    () => props.csrf,
);

const settingsHref = computed(() => `/w/${props.workspaceId}/publishing?view=channels`);

function channelLink(network: PublishingChannelKey): NavigationItem {
    return {
        id: network,
        label: [channelDisplayName(network), channelDisplayName(network)],
        href: `/w/${props.workspaceId}/publishing?network=${network}`,
        icon: 'send',
        matchQuery: { network },
    };
}

/** One row per network the server says the reader is connected on, shown as the profile it sends
 * through; the row still links to the network when that profile is not in the list. */
const connected = computed(() =>
    props.networks.flatMap((network) => {
        if (!props.channels[network]?.connected) return [];
        const account = channelAccount(props.accounts, network);
        const name = account?.displayName || channelDisplayName(network);
        return [{ network, account, name, link: channelLink(network) }];
    }),
);
/** Networks the platform offers that the reader can still connect a profile on. */
const unconnected = computed(() =>
    connectableNetworks(props.channels).filter((network) => !connected.value.some((row) => row.network === network)),
);
</script>

<template>
    <SidebarGroup>
        <div class="flex items-center justify-between gap-1 pr-1">
            <SidebarGroupLabel>{{ t('social.channels.title') }}</SidebarGroupLabel>
            <div class="flex items-center gap-0.5 group-data-[collapsible=icon]:hidden">
                <Link
                    :aria-label="t('social.channels.settings')"
                    :href="settingsHref"
                    :on-success="() => emit('navigate')"
                    :title="t('social.channels.settings')"
                    class="grid size-7 place-items-center rounded-md text-sidebar-foreground/70 transition-colors hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                >
                    <Settings class="size-4" />
                </Link>
                <DropdownMenu v-if="unconnected.length">
                    <DropdownMenuTrigger
                        :aria-label="t('social.channels.connect')"
                        :disabled="busy"
                        :title="t('social.channels.connect')"
                        class="grid size-7 place-items-center rounded-md text-sidebar-foreground/70 transition-colors hover:bg-sidebar-accent hover:text-sidebar-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                    >
                        <Plus class="size-4" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                        <DropdownMenuLabel>{{ t('social.channels.connect') }}</DropdownMenuLabel>
                        <DropdownMenuItem v-for="network in unconnected" :key="network" @select="connect(network)">
                            <SocialProviderIcon :provider="network" class="size-4" />
                            {{ channelDisplayName(network) }}
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </div>
        <SidebarMenu>
            <SidebarMenuItem v-for="row in connected" :key="row.network">
                <SidebarMenuButton
                    :is-active="isContextItemActive(url, row.link)"
                    :tooltip="`${row.name} · ${channelDisplayName(row.network)}`"
                    as-child
                    size="lg"
                >
                    <Link
                        :aria-current="isContextItemActive(url, row.link) ? 'page' : undefined"
                        :aria-describedby="
                            row.account?.health === 'needs_reconnect' ? `channel-reconnect-${row.network}` : undefined
                        "
                        :aria-label="`${row.name} (${channelDisplayName(row.network)})`"
                        :href="row.link.href"
                        :on-success="() => emit('navigate')"
                    >
                        <ChannelAvatar
                            :avatar-url="row.account?.avatarUrl"
                            @failed="reportPicture(row.account?.id)"
                            :health="row.account?.health ?? 'connected'"
                            :name="row.name"
                            :network="row.network"
                            size="sm"
                        />
                        <span class="min-w-0 flex-1 truncate">{{ row.name }}</span>
                        <span
                            v-if="row.account?.health === 'needs_reconnect'"
                            :id="`channel-reconnect-${row.network}`"
                            class="text-xs text-destructive"
                            >{{ t('social.channels.reconnect') }}</span
                        >
                    </Link>
                </SidebarMenuButton>
            </SidebarMenuItem>
        </SidebarMenu>
        <template v-if="unconnected.length">
            <SidebarGroupLabel class="mt-2">{{
                connected.length ? t('social.channels.connectMore') : t('social.channels.connect')
            }}</SidebarGroupLabel>
            <div
                class="flex flex-wrap gap-2 px-2 group-data-[collapsible=icon]:flex-col group-data-[collapsible=icon]:px-0"
            >
                <button
                    v-for="network in unconnected"
                    :key="network"
                    :aria-label="t('social.channels.connectNetwork', { network: channelDisplayName(network) })"
                    :disabled="busy"
                    :title="t('social.channels.connectNetwork', { network: channelDisplayName(network) })"
                    class="grid size-8 place-items-center rounded-lg border bg-background text-foreground transition-colors hover:bg-sidebar-accent focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none disabled:opacity-50"
                    type="button"
                    @click="connect(network)"
                >
                    <SocialProviderIcon :provider="network" class="size-4" />
                </button>
            </div>
        </template>
        <p v-if="error" class="px-2 pt-2 text-xs text-destructive" role="alert">{{ error }}</p>
    </SidebarGroup>
</template>
