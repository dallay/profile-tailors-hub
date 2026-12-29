<script lang="ts" setup>
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import { isContextItemActive, type NavigationItem } from '@/lib/application-navigation';
import { ownAccount, type ChannelAccount } from '@/features/social/domain/account-shares';
import { ALL_CHANNELS, channelDisplayName, type PublishingChannelKey } from '@/features/social/domain/composer';
import { useI18n } from 'vue-i18n';
import { cn } from '@/lib/utils';

const props = defineProps<{ accounts: ChannelAccount[]; url: string; workspaceId: string }>();
const emit = defineEmits<{ navigate: [] }>();
const { t } = useI18n();

function channelLink(network: PublishingChannelKey): NavigationItem {
    return {
        id: network,
        label: [channelDisplayName(network), channelDisplayName(network)],
        href: `/w/${props.workspaceId}/publishing?network=${network}`,
        icon: 'send',
        matchQuery: { network },
    };
}

/** One row per network the reader posts to, shown as the profile it is sent through. */
const connected = computed(() =>
    ALL_CHANNELS.flatMap((network) => {
        const account = ownAccount(props.accounts, network);
        if (!account) return [];
        const name = account.displayName || channelDisplayName(network);
        return [{ network, account, name, link: channelLink(network) }];
    }),
);
const unconnected = computed(() =>
    ALL_CHANNELS.filter((network) => !connected.value.some((row) => row.network === network)),
);

function initials(name: string) {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0]?.toUpperCase())
        .join('');
}
</script>

<template>
    <SidebarGroup>
        <SidebarGroupLabel>{{ t('social.channels.title') }}</SidebarGroupLabel>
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
                        :aria-label="`${row.name} (${channelDisplayName(row.network)})`"
                        :href="row.link.href"
                        :on-success="() => emit('navigate')"
                    >
                        <span class="relative shrink-0">
                            <Avatar class="size-8">
                                <AvatarImage v-if="row.account.avatarUrl" :src="row.account.avatarUrl" alt="" />
                                <AvatarFallback class="text-xs">{{ initials(row.name) }}</AvatarFallback>
                            </Avatar>
                            <span
                                :class="
                                    cn(
                                        'absolute -top-0.5 -left-0.5 size-2.5 rounded-full border-2 border-sidebar bg-chart-2',
                                        row.account.health === 'needs_reconnect' && 'bg-destructive',
                                    )
                                "
                                aria-hidden="true"
                            />
                            <span
                                aria-hidden="true"
                                class="absolute -right-1 -bottom-1 grid size-4 place-items-center rounded-full border-2 border-sidebar bg-foreground p-0.5 text-background"
                            >
                                <SocialProviderIcon :provider="row.network" class="size-2" />
                            </span>
                        </span>
                        <span class="min-w-0 flex-1 truncate">{{ row.name }}</span>
                        <span v-if="row.account.health === 'needs_reconnect'" class="text-xs text-destructive">{{
                            t('social.channels.reconnect')
                        }}</span>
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
                <Link
                    v-for="network in unconnected"
                    :key="network"
                    :aria-current="isContextItemActive(url, channelLink(network)) ? 'page' : undefined"
                    :aria-label="t('social.channels.connectNetwork', { network: channelDisplayName(network) })"
                    :href="channelLink(network).href"
                    :title="t('social.channels.connectNetwork', { network: channelDisplayName(network) })"
                    :class="
                        cn(
                            'grid size-8 place-items-center rounded-lg border bg-background text-foreground transition-colors hover:bg-sidebar-accent focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none',
                            isContextItemActive(url, channelLink(network)) && 'border-foreground bg-sidebar-accent',
                        )
                    "
                    :on-success="() => emit('navigate')"
                >
                    <SocialProviderIcon :provider="network" class="size-4" />
                </Link>
            </div>
        </template>
    </SidebarGroup>
</template>
