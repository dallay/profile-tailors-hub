<script lang="ts" setup>
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import type { PublishingChannelKey } from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';

const props = withDefaults(
    defineProps<{
        network: PublishingChannelKey;
        name: string;
        avatarUrl?: string | null;
        size?: 'sm' | 'md' | 'lg';
        /** Shows a status dot: green when the profile works, red when it must be reconnected. */
        health?: string;
    }>(),
    { avatarUrl: null, size: 'md', health: undefined },
);
/** The picture did not load, as when the provider's link expired or the member changed it. */
const emit = defineEmits<{ failed: [] }>();

function loaded(status: string) {
    if (status === 'error') emit('failed');
}

const sizes = {
    sm: { avatar: 'size-8', badge: 'size-4 -right-1 -bottom-1', icon: 'size-2' },
    md: { avatar: 'size-10', badge: 'size-5 -right-1 -bottom-1', icon: 'size-2.5' },
    lg: { avatar: 'size-12', badge: 'size-6 -right-1 -bottom-1', icon: 'size-3' },
} as const;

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
    <!-- The account is always named next to its avatar, so the initials stay out of its label. -->
    <span aria-hidden="true" class="relative inline-flex shrink-0">
        <Avatar :class="sizes[props.size].avatar">
            <AvatarImage v-if="avatarUrl" :src="avatarUrl" alt="" @loading-status-change="loaded" />
            <AvatarFallback class="text-xs font-medium">{{ initials(name) }}</AvatarFallback>
        </Avatar>
        <span
            v-if="health"
            :class="
                cn(
                    'absolute -top-0.5 -left-0.5 size-2.5 rounded-full border-2 border-sidebar bg-chart-2',
                    health === 'needs_reconnect' && 'bg-destructive',
                )
            "
            aria-hidden="true"
        />
        <span
            :class="
                cn(
                    'absolute grid place-items-center rounded-full border-2 border-background bg-foreground p-0.5 text-background',
                    sizes[props.size].badge,
                )
            "
            aria-hidden="true"
        >
            <SocialProviderIcon :class="sizes[props.size].icon" :provider="network" />
        </span>
    </span>
</template>
