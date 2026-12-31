<script lang="ts" setup>
import { toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { type Subscriber, useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { isOwner, publicFormUrl } = workspace;
const { subscribers } = toRefs(workspace.props);
const { t } = useI18n();

function referralUrl(subscriber: Subscriber) {
    return `${publicFormUrl.value}&ref=${encodeURIComponent(subscriber.referral_code)}`;
}
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">
            {{ t('newsletters.referrals.title') }}
        </h2>
        <p class="text-sm text-muted-foreground">
            {{ t('newsletters.referrals.description') }}
        </p>
    </header>
    <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{ t('newsletters.referrals.ownerOnly') }}
    </p>
    <Empty v-else-if="!subscribers?.data.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('newsletters.referrals.emptyTitle') }}</EmptyTitle>
            <EmptyDescription>{{ t('newsletters.referrals.emptyDescription') }} </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-3">
        <article
            v-for="subscriber in subscribers?.data ?? []"
            :key="subscriber.id"
            class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-4"
        >
            <div class="min-w-0">
                <p class="font-medium">{{ subscriber.email }}</p>
                <p class="text-sm text-muted-foreground">
                    {{ subscriber.referral_count }}
                    {{ t('newsletters.referrals.confirmed') }} ·
                    <span class="font-mono">{{ subscriber.referral_code }}</span>
                </p>
            </div>
            <Button as-child size="sm" variant="outline">
                <a :href="referralUrl(subscriber)" rel="noopener noreferrer" target="_blank"
                    >{{ t('newsletters.referrals.open') }}
                </a>
            </Button>
        </article>
    </div>
    <nav v-if="subscribers" :aria-label="t('newsletters.referrals.pages')" class="flex justify-between gap-3">
        <Link
            v-if="subscribers.previous_page_url"
            :href="subscribers.previous_page_url"
            class="text-brand-red-text underline"
            preserve-state
            >{{ t('newsletters.referrals.previous') }}
        </Link>
        <Link
            v-if="subscribers.next_page_url"
            :href="subscribers.next_page_url"
            class="ml-auto text-brand-red-text underline"
            preserve-state
            >{{ t('newsletters.referrals.more') }}
        </Link>
    </nav>
</template>
