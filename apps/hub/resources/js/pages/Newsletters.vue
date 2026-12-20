<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
type Subscriber = { id: number; email: string; status: string; consent_source: string; consented_at: number };
type Campaign = {
    id: number;
    subject: string;
    body: string;
    revision: number;
    state: string;
    sent: number;
    pending: number;
    uncertain: number;
    suppressed: number;
    failed: number;
    updated_at: number;
};
type Paginated<T> = {
    data: T[];
    current_page: number;
    previous_page_url: string | null;
    next_page_url: string | null;
};
const props = defineProps<{
    activeWorkspace: { id: number; role: string };
    mailDriver: string;
    csrfToken: string;
    subscribers: Paginated<Subscriber> | null;
    campaigns: Paginated<Campaign>;
}>();
const path = '/w/' + props.activeWorkspace.id + '/newsletters';
// Sending to the subscriber list and recording an unsubscribe are owner actions.
const isOwner = computed(() => props.activeWorkspace.role === 'owner');
const options = { headers: { 'X-CSRF-TOKEN': props.csrfToken }, preserveScroll: true };
const page = usePage();
const activeTab = new URLSearchParams(page.url.split('?')[1] ?? '').get('tab');
const tab = ref<'campaigns' | 'subscribers'>(activeTab === 'subscribers' ? 'subscribers' : 'campaigns');
const campaignForm = useForm({ subject: '', body: '', revision: undefined as number | undefined });
const subscriberForm = useForm({ email: '', consent_source: '', confirmed: false });
const sendForm = useForm({ revision: 0 });
const actionForm = useForm({});
const editing = ref<Campaign>();
const campaignBodyError = computed(() =>
    isCampaignBodyWithinByteLimit(campaignForm.body)
        ? undefined
        : t('Content must be 100,000 UTF-8 bytes or less.', 'El contenido no puede superar 100.000 bytes UTF-8.'),
);
const busy = computed(
    () => campaignForm.processing || subscriberForm.processing || sendForm.processing || actionForm.processing,
);
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    if (!flash) return undefined;
    const messages = {
        campaign_queued: t('Campaign queued.', 'Campaña puesta en cola.'),
        campaign_saved: t('Draft saved.', 'Borrador guardado.'),
        subscriber_added: t('Subscriber added.', 'Suscriptor añadido.'),
        subscriber_unsubscribed: t('Subscriber unsubscribed.', 'Suscriptor dado de baja.'),
    };
    return messages[flash.code as keyof typeof messages];
});
function newsletterError(errors: object) {
    return (errors as { newsletter?: string }).newsletter;
}
function clearAllNewsletterErrors() {
    campaignForm.clearErrors();
    subscriberForm.clearErrors();
    sendForm.clearErrors();
    actionForm.clearErrors();
}
const formError = computed(
    () =>
        newsletterError(campaignForm.errors) ||
        newsletterError(subscriberForm.errors) ||
        newsletterError(sendForm.errors) ||
        newsletterError(actionForm.errors),
);

function mutationUrl(url: string) {
    const state = new URLSearchParams({
        subscribers_page: String(props.subscribers?.current_page ?? 1),
        campaigns_page: String(props.campaigns.current_page),
        tab: tab.value,
    });
    return `${url}?${state.toString()}`;
}

function edit(campaign?: Campaign) {
    if (busy.value) return;
    editing.value = campaign;
    campaignForm.subject = campaign?.subject ?? '';
    campaignForm.body = campaign?.body ?? '';
    campaignForm.revision = campaign?.revision;
    campaignForm.clearErrors();
}

function saveCampaign() {
    if (!isCampaignBodyWithinByteLimit(campaignForm.body)) return;
    campaignForm.post(mutationUrl(path + '/campaigns' + (editing.value ? '/' + editing.value.id : '')), {
        ...options,
        onSuccess: () => {
            clearAllNewsletterErrors();
            editing.value = undefined;
            campaignForm.reset();
        },
    });
}

function saveSubscriber() {
    subscriberForm.post(mutationUrl(path + '/subscribers'), {
        ...options,
        onSuccess: () => {
            clearAllNewsletterErrors();
            subscriberForm.reset();
        },
    });
}

function unsubscribe(id: number) {
    actionForm.post(mutationUrl(path + '/subscribers/' + id + '/unsubscribe'), {
        ...options,
        onSuccess: clearAllNewsletterErrors,
    });
}
function send(campaign: Campaign) {
    if (
        busy.value ||
        !window.confirm(
            t(
                'Send this campaign to all currently subscribed contacts?',
                '¿Enviar esta campaña a todos los contactos suscritos actualmente?',
            ),
        )
    )
        return;
    sendForm.revision = campaign.revision;
    sendForm.post(mutationUrl(path + '/campaigns/' + campaign.id + '/send'), {
        ...options,
        onSuccess: () => {
            clearAllNewsletterErrors();
            editing.value = undefined;
            campaignForm.reset();
        },
    });
}
</script>
<template>
    <WorkspaceShell :title="t('Newsletters', 'Boletines')">
        <div>
            <h1 class="text-2xl font-semibold">{{ t('Newsletters', 'Boletines') }}</h1>
            <p class="mt-1 text-sm text-muted-foreground">
                {{
                    t(
                        'Prepare campaigns and manage consent in this workspace.',
                        'Prepara campañas y gestiona el consentimiento en este espacio.',
                    )
                }}
            </p>
        </div>
        <p v-if="mailDriver === 'log'" class="rounded-lg border p-4 text-sm">
            {{
                t(
                    'The log mailer is active. Newsletter messages are blocked outside tests and are not delivered.',
                    'El mailer de registro está activo. Los mensajes de Newsletters se bloquean fuera de las pruebas y no se entregan.',
                )
            }}
        </p>
        <p class="rounded-lg border p-4 text-sm">
            {{
                t(
                    'Campaigns are sent to contacts subscribed when sending begins.',
                    'Las campañas se envían a los contactos suscritos cuando comienza el envío.',
                )
            }}
        </p>
        <div class="flex gap-2">
            <Button
                :variant="tab === 'campaigns' ? 'default' : 'outline'"
                :disabled="busy"
                @click="tab = 'campaigns'"
                >{{ t('Campaigns', 'Campañas') }}</Button
            ><Button
                :variant="tab === 'subscribers' ? 'default' : 'outline'"
                :disabled="busy"
                @click="tab = 'subscribers'"
                >{{ t('Subscribers', 'Suscriptores') }}</Button
            >
        </div>
        <output v-if="feedback" class="text-sm text-muted-foreground">{{ feedback }}</output>
        <p v-if="formError" role="alert" class="text-sm text-destructive">{{ formError }}</p>
        <template v-if="tab === 'campaigns'">
            <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="saveCampaign">
                <h2 class="font-semibold">
                    {{ editing ? t('Edit draft', 'Editar borrador') : t('New draft', 'Nuevo borrador') }}
                </h2>
                <label class="grid gap-1 text-sm"
                    >{{ t('Subject', 'Asunto')
                    }}<input
                        v-model="campaignForm.subject"
                        required
                        maxlength="200"
                        :disabled="busy"
                        class="rounded-md border bg-background p-2"
                /></label>
                <p v-if="campaignForm.errors.subject" role="alert" class="text-sm text-destructive">
                    {{ campaignForm.errors.subject }}
                </p>
                <label class="grid gap-1 text-sm"
                    >{{ t('Content', 'Contenido')
                    }}<textarea
                        v-model="campaignForm.body"
                        required
                        rows="7"
                        :disabled="busy"
                        class="rounded-md border bg-background p-2"
                    />
                </label>
                <p v-if="campaignBodyError || campaignForm.errors.body" role="alert" class="text-sm text-destructive">
                    {{ campaignBodyError || campaignForm.errors.body }}
                </p>
                <div class="flex gap-2">
                    <Button type="submit" :disabled="busy || editing?.state === 'queued'">{{
                        t('Save draft', 'Guardar borrador')
                    }}</Button
                    ><Button
                        v-if="isOwner && editing && editing.state === 'draft'"
                        type="button"
                        variant="outline"
                        :disabled="
                            busy || campaignForm.subject !== editing.subject || campaignForm.body !== editing.body
                        "
                        @click="send(editing)"
                        >{{ t('Send campaign', 'Enviar campaña') }}</Button
                    ><Button v-if="editing" type="button" variant="outline" :disabled="busy" @click="edit()">{{
                        t('Cancel', 'Cancelar')
                    }}</Button>
                </div>
                <p
                    v-if="
                        editing &&
                        editing.state === 'draft' &&
                        (campaignForm.subject !== editing.subject || campaignForm.body !== editing.body)
                    "
                    class="text-sm text-muted-foreground"
                >
                    {{ t('Save your changes before sending.', 'Guarda los cambios antes de enviar.') }}
                </p>
            </form>
            <section class="max-w-2xl divide-y rounded-lg border">
                <p v-if="!campaigns.data.length" class="p-4 text-sm text-muted-foreground">
                    {{ t('No drafts yet.', 'Todavía no hay borradores.') }}
                </p>
                <button
                    v-for="campaign in campaigns.data"
                    :key="campaign.id"
                    class="block w-full p-4 text-left hover:bg-muted"
                    :disabled="busy"
                    @click="edit(campaign)"
                >
                    <span class="font-medium">{{ campaign.subject }}</span
                    ><span class="block text-sm text-muted-foreground"
                        >{{ campaign.state === 'queued' ? t('Queued', 'En cola') : t('Draft', 'Borrador')
                        }}<template v-if="campaign.state === 'queued'">
                            · {{ campaign.sent }} {{ t('accepted by mailer', 'aceptados por el transporte') }} ·
                            {{ campaign.pending }} {{ t('pending', 'pendientes') }} · {{ campaign.uncertain }}
                            {{ t('uncertain', 'inciertos') }} · {{ campaign.failed }} {{ t('failed', 'fallidos') }} ·
                            {{ campaign.suppressed }}
                            {{ t('suppressed', 'excluidos') }}</template
                        >
                        · {{ new Date(campaign.updated_at * 1000).toLocaleString() }}</span
                    >
                </button>
            </section>
            <nav
                v-if="campaigns.previous_page_url || campaigns.next_page_url"
                class="flex max-w-2xl justify-between"
                :aria-label="t('Campaign pages', 'Páginas de campañas')"
            >
                <Link
                    v-if="campaigns.previous_page_url"
                    :href="campaigns.previous_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{ t('Previous campaigns', 'Campañas anteriores') }}
                </Link>
                <span v-else />
                <Link
                    v-if="campaigns.next_page_url"
                    :href="campaigns.next_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{ t('More campaigns', 'Más campañas') }}
                </Link>
            </nav>
        </template>
        <template v-else>
            <p class="text-sm">
                {{ t('Public subscription page', 'Página pública de suscripción') }}
                <a
                    class="text-primary underline"
                    :href="'/newsletters/subscribe/' + activeWorkspace.id"
                    target="_blank"
                    rel="noopener noreferrer"
                    >{{ t('Open', 'Abrir') }}</a
                >
            </p>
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
                <p v-if="subscriberForm.errors.email" role="alert" class="text-sm text-destructive">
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
                <p v-if="subscriberForm.errors.consent_source" role="alert" class="text-sm text-destructive">
                    {{ subscriberForm.errors.consent_source }}
                </p>
                <label class="flex items-start gap-2 text-sm"
                    ><input
                        v-model="subscriberForm.confirmed"
                        type="checkbox"
                        required
                        :disabled="busy"
                        class="mt-1"
                    />{{
                        t(
                            'I have permission to send this person newsletters.',
                            'Tengo permiso para enviar boletines a esta persona.',
                        )
                    }}</label
                >
                <p v-if="subscriberForm.errors.confirmed" role="alert" class="text-sm text-destructive">
                    {{ subscriberForm.errors.confirmed }}
                </p>
                <Button type="submit" :disabled="busy" class="w-fit">{{
                    t('Add subscriber', 'Añadir suscriptor')
                }}</Button>
            </form>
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
                    class="text-primary underline"
                >
                    {{ t('Previous subscribers', 'Suscriptores anteriores') }}
                </Link>
                <span v-else />
                <Link
                    v-if="subscribers.next_page_url"
                    :href="subscribers.next_page_url"
                    preserve-state
                    class="text-primary underline"
                >
                    {{ t('More subscribers', 'Más suscriptores') }}
                </Link>
            </nav>
        </template>
        <p class="text-xs text-muted-foreground">
            {{ t('Each list shows up to 50 records per page.', 'Cada lista muestra hasta 50 registros por página.') }}
        </p>
    </WorkspaceShell>
</template>
