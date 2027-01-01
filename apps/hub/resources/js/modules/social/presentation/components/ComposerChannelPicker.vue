<script lang="ts" setup>
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Plus } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import ChannelAvatar from '@/modules/social/presentation/components/ChannelAvatar.vue';
import { channelAccount, type ChannelAccount } from '@/modules/social/domain/account-shares';
import { channelDisplayName, type PublishingChannelKey } from '@/modules/social/domain/composer';
import { useI18n } from 'vue-i18n';
import { cn } from '@/lib/utils';

const props = defineProps<{
    /** Channels the post can go to: connected ones, or every one in drafts-only mode. */
    channels: PublishingChannelKey[];
    selected: PublishingChannelKey[];
    accounts: ChannelAccount[];
    /** Channels the reader can still connect from here. */
    connectable: PublishingChannelKey[];
    /** An existing post keeps its channel. */
    locked?: boolean;
    busy?: boolean;
}>();

const emit = defineEmits<{
    toggle: [network: PublishingChannelKey];
    connect: [network: PublishingChannelKey];
}>();
const { t } = useI18n();

function account(network: PublishingChannelKey) {
    return channelAccount(props.accounts, network);
}

function accountName(network: PublishingChannelKey) {
    return account(network)?.displayName || channelDisplayName(network);
}
</script>

<template>
    <fieldset class="flex flex-wrap items-center gap-3">
        <legend class="sr-only">{{ t('social.channels.title') }}</legend>
        <button
            v-for="network in channels"
            :key="network"
            :aria-pressed="selected.includes(network)"
            :class="
                cn(
                    'relative cursor-pointer rounded-full outline-none transition focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-default',
                    !selected.includes(network) && 'opacity-40 grayscale hover:opacity-70',
                )
            "
            :disabled="locked"
            :title="accountName(network)"
            type="button"
            @click="emit('toggle', network)"
        >
            <ChannelAvatar :avatar-url="account(network)?.avatarUrl" :name="accountName(network)" :network="network" />
            <span class="sr-only">{{ accountName(network) }} ({{ channelDisplayName(network) }})</span>
        </button>
        <DropdownMenu v-if="connectable.length && !locked">
            <DropdownMenuTrigger as-child>
                <Button
                    :aria-label="t('social.channels.connect')"
                    :disabled="busy"
                    class="size-10 rounded-full border-dashed"
                    size="icon"
                    variant="outline"
                >
                    <Plus />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
                <DropdownMenuLabel>{{ t('social.channels.connect') }}</DropdownMenuLabel>
                <DropdownMenuItem v-for="network in connectable" :key="network" @select="emit('connect', network)">
                    <SocialProviderIcon :provider="network" class="size-4" />
                    {{ channelDisplayName(network) }}
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    </fieldset>
</template>
