<script setup lang="ts">
import { computed, toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';
import NewsletterSubscriberImport from './NewsletterSubscriberImport.vue';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { subscriberForm, actionForm, busy, isOwner, path, mutationUrl, requestOptions, clearErrors, tabUrl } = workspace;
const { subscribers, activeSegment } = toRefs(workspace.props);
const allSubscribersUrl = computed(() => tabUrl('subscribers'));

function saveSubscriber() {
    subscriberForm.post(mutationUrl(path + '/subscribers', 'subscribers'), {
        ...requestOptions(),
        onSuccess: () => {
            clearErrors();
            subscriberForm.reset();
        },
    });
}

// Recording an unsubscribe is an owner action; the server enforces it as well.
function unsubscribe(id: string) {
    actionForm.post(mutationUrl(path + '/subscribers/' + id + '/unsubscribe', 'subscribers'), {
        ...requestOptions(),
        onSuccess: clearErrors,
    });
}
</script>

<template>
    <div v-if="activeSegment" class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-4">
        <p class="text-sm">
            {{ t('Segment: ', 'Segmento: ') }}<span class="font-medium">{{ activeSegment.name }}</span> ·
            {{ activeSegment.subscriberCount }}
            {{ t('matching subscribers', 'suscriptores coincidentes') }}
        </p>
        <Button as-child variant="outline" size="sm">
            <Link :href="allSubscribersUrl">{{ t('Clear segment', 'Quitar segmento') }}</Link>
        </Button>
    </div>
    <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="saveSubscriber">
        <h2 class="font-semibold">{{ t('Add subscriber', 'Añadir suscriptor') }}</h2>
        <label class="grid gap-1 text-sm"
            >{{ t('Email', 'Correo electrónico')
            }}<input
                v-model="subscriberForm.email"
                type="email"
                required
                maxlength="254"
                :disabled="busy"
                class="rounded-md border bg-background p-2"
        /></label>
        <p v-if="subscriberForm.errors.email" role="alert" class="text-sm text-brand-destructive-text">
            {{ subscriberForm.errors.email }}
        </p>
        <label class="grid gap-1 text-sm"
            >{{ t('Consent evidence', 'Evidencia de consentimiento')
            }}<input
                v-model="subscriberForm.consent_source"
                required
                maxlength="500"
                :disabled="busy"
                class="rounded-md border bg-background p-2"
                :placeholder="t('How and when was consent given?', '¿Cómo y cuándo dio su consentimiento?')"
        /></label>
        <p v-if="subscriberForm.errors.consent_source" role="alert" class="text-sm text-brand-destructive-text">
            {{ subscriberForm.errors.consent_source }}
        </p>
        <label class="flex items-start gap-2 text-sm"
            ><input v-model="subscriberForm.confirmed" type="checkbox" required :disabled="busy" class="mt-1" />{{
                t(
                    'I have permission to send this person newsletters.',
                    'Tengo permiso para enviar boletines a esta persona.',
                )
            }}</label
        >
        <p v-if="subscriberForm.errors.confirmed" role="alert" class="text-sm text-brand-destructive-text">
            {{ subscriberForm.errors.confirmed }}
        </p>
        <Button type="submit" :disabled="busy" class="w-fit">{{ t('Add subscriber', 'Añadir suscriptor') }}</Button>
    </form>
    <NewsletterSubscriberImport v-if="isOwner" />
    <section v-if="isOwner && subscribers" class="max-w-2xl divide-y rounded-lg border">
        <p v-if="!subscribers.data.length" class="p-4 text-sm text-muted-foreground">
            {{ t('No subscribers yet.', 'Todavía no hay suscriptores.') }}
        </p>
        <div
            v-for="subscriber in subscribers.data"
            :key="subscriber.id"
            class="flex flex-wrap items-center justify-between gap-2 p-4"
        >
            <div class="min-w-0">
                <p class="break-all font-medium">{{ subscriber.email }}</p>
                <p class="text-sm text-muted-foreground">
                    {{
                        subscriber.status === 'subscribed'
                            ? t('Subscribed', 'Suscrito')
                            : subscriber.status === 'pending'
                              ? t('Awaiting confirmation', 'Pendiente de confirmación')
                              : t('Unsubscribed', 'Dado de baja')
                    }}
                    · {{ subscriber.consent_source }}
                </p>
            </div>
            <Button
                v-if="isOwner && subscriber.status !== 'unsubscribed'"
                size="sm"
                variant="outline"
                :disabled="busy"
                @click="unsubscribe(subscriber.id)"
                >{{ t('Record unsubscribe', 'Registrar baja') }}</Button
            >
        </div>
    </section>
    <nav
        v-if="isOwner && subscribers && (subscribers.previous_page_url || subscribers.next_page_url)"
        class="flex max-w-2xl justify-between"
        :aria-label="t('Subscriber pages', 'Páginas de suscriptores')"
    >
        <Link
            v-if="subscribers.previous_page_url"
            :href="subscribers.previous_page_url"
            preserve-state
            class="text-brand-red-text underline"
        >
            {{ t('Previous subscribers', 'Suscriptores anteriores') }}
        </Link>
        <span v-else />
        <Link
            v-if="subscribers.next_page_url"
            :href="subscribers.next_page_url"
            preserve-state
            class="text-brand-red-text underline"
        >
            {{ t('More subscribers', 'Más suscriptores') }}
        </Link>
    </nav>
</template>
