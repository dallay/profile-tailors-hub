<script lang="ts" setup>
import { toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { type Subscriber, useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { isOwner, publicFormUrl } = workspace;
const { subscribers } = toRefs(workspace.props);

function referralUrl(subscriber: Subscriber) {
    return `${publicFormUrl.value}&ref=${encodeURIComponent(subscriber.referral_code)}`;
}
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">
            {{ t('Subscriber referrals', 'Referidos de suscriptores') }}
        </h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Only subscribers who confirm their address count as referrals. This version has no rewards.',
                    'Solo cuentan como referidos quienes confirman su dirección. Esta versión no ofrece premios.',
                )
            }}
        </p>
    </header>
    <p v-if="!isOwner" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{
            t(
                'Only workspace owners can view referral links.',
                'Solo los propietarios del espacio pueden ver enlaces de referidos.',
            )
        }}
    </p>
    <Empty v-else-if="!subscribers?.data.length">
        <EmptyHeader>
            <EmptyTitle>{{ t('No subscribers yet', 'Todavía no hay suscriptores') }}</EmptyTitle>
            <EmptyDescription
                >{{
                    t(
                        'Referral links appear after a subscriber joins this publication.',
                        'Los enlaces aparecen cuando alguien se suscribe a esta publicación.',
                    )
                }}
            </EmptyDescription>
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
                    {{ t('confirmed referrals', 'referidos confirmados') }} ·
                    <span class="font-mono">{{ subscriber.referral_code }}</span>
                </p>
            </div>
            <Button as-child size="sm" variant="outline">
                <Link :href="referralUrl(subscriber)" rel="noopener noreferrer" target="_blank"
                    >{{ t('Open referral form', 'Abrir formulario de referido') }}
                </Link>
            </Button>
        </article>
    </div>
    <nav
        v-if="subscribers"
        :aria-label="t('Referral pages', 'Páginas de referidos')"
        class="flex justify-between gap-3"
    >
        <Link
            v-if="subscribers.previous_page_url"
            :href="subscribers.previous_page_url"
            class="text-brand-red-text underline"
            preserve-state
            >{{ t('Previous', 'Anterior') }}
        </Link>
        <Link
            v-if="subscribers.next_page_url"
            :href="subscribers.next_page_url"
            class="ml-auto text-brand-red-text underline"
            preserve-state
            >{{ t('More', 'Más') }}
        </Link>
    </nav>
</template>
