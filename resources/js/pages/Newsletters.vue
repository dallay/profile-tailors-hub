<script setup lang="ts">
import { ref } from 'vue';
import { router } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { RequestError, post } from '@/lib/workspace-requests';
import { t } from '@/lib/locale';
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
const props = defineProps<{
    activeWorkspace: { id: number };
    csrfToken: string;
    mailDriver: string;
    subscribers: Subscriber[];
    campaigns: Campaign[];
}>();
const path = '/w/' + props.activeWorkspace.id + '/newsletters';
const tab = ref<'campaigns' | 'subscribers'>('campaigns');
const busy = ref(false),
    error = ref(''),
    subject = ref(''),
    body = ref(''),
    email = ref(''),
    source = ref(''),
    confirmed = ref(false);
const editing = ref<Campaign>();
function edit(campaign?: Campaign) {
    editing.value = campaign;
    subject.value = campaign?.subject ?? '';
    body.value = campaign?.body ?? '';
    error.value = '';
}
async function submit(kind: 'campaign' | 'subscriber', id?: number) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    try {
        if (kind === 'campaign') {
            const data: Record<string, string | number> = { subject: subject.value, body: body.value };
            if (editing.value) data.revision = editing.value.revision;
            await post(path + '/campaigns' + (editing.value ? '/' + editing.value.id : ''), data, props.csrfToken);
            edit();
        } else if (id) {
            await post(path + '/subscribers/' + id + '/unsubscribe', {}, props.csrfToken);
        } else {
            await post(
                path + '/subscribers',
                { email: email.value, consent_source: source.value, confirmed: confirmed.value },
                props.csrfToken,
            );
            email.value = '';
            source.value = '';
            confirmed.value = false;
        }
        router.reload({ only: ['subscribers', 'campaigns'] });
    } catch (reason) {
        error.value =
            reason instanceof RequestError && reason.status === 409
                ? t(
                      'Already exists or changed. Refresh before trying again. Unsubscribed contacts stay suppressed.',
                      'Ya existe o ha cambiado. Actualiza antes de volver a intentarlo. Las bajas siguen excluidas.',
                  )
                : t(
                      'Could not save. Check the fields and try again.',
                      'No se pudo guardar. Revisa los campos y vuelve a intentarlo.',
                  );
    } finally {
        busy.value = false;
    }
}
async function send(campaign: Campaign) {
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
    busy.value = true;
    error.value = '';
    try {
        await post(path + '/campaigns/' + campaign.id + '/send', { revision: campaign.revision }, props.csrfToken);
        edit();
        router.reload({ only: ['campaigns'] });
    } catch {
        error.value = t(
            'Could not queue the campaign. Refresh and try again.',
            'No se pudo poner la campaña en cola. Actualiza y vuelve a intentarlo.',
        );
    } finally {
        busy.value = false;
    }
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
                    'The log mailer is active. Messages are written to logs and are not delivered.',
                    'El correo de registro está activo. Los mensajes se escriben en los registros y no se entregan.',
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
            <Button :variant="tab === 'campaigns' ? 'default' : 'outline'" @click="tab = 'campaigns'">{{
                t('Campaigns', 'Campañas')
            }}</Button
            ><Button :variant="tab === 'subscribers' ? 'default' : 'outline'" @click="tab = 'subscribers'">{{
                t('Subscribers', 'Suscriptores')
            }}</Button>
        </div>
        <p v-if="error" role="alert" class="text-destructive">{{ error }}</p>
        <template v-if="tab === 'campaigns'">
            <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="submit('campaign')">
                <h2 class="font-semibold">
                    {{ editing ? t('Edit draft', 'Editar borrador') : t('New draft', 'Nuevo borrador') }}
                </h2>
                <label class="grid gap-1 text-sm"
                    >{{ t('Subject', 'Asunto')
                    }}<input v-model="subject" required maxlength="200" class="rounded-md border bg-background p-2"
                /></label>
                <label class="grid gap-1 text-sm"
                    >{{ t('Content', 'Contenido')
                    }}<textarea
                        v-model="body"
                        required
                        rows="7"
                        maxlength="100000"
                        class="rounded-md border bg-background p-2"
                    />
                </label>
                <div class="flex gap-2">
                    <Button type="submit" :disabled="busy || editing?.state === 'queued'">{{
                        t('Save draft', 'Guardar borrador')
                    }}</Button
                    ><Button
                        v-if="editing && editing.state === 'draft'"
                        type="button"
                        variant="outline"
                        :disabled="busy || subject !== editing.subject || body !== editing.body"
                        @click="send(editing)"
                        >{{ t('Send campaign', 'Enviar campaña') }}</Button
                    ><Button v-if="editing" type="button" variant="outline" @click="edit()">{{
                        t('Cancel', 'Cancelar')
                    }}</Button>
                </div>
                <p
                    v-if="
                        editing && editing.state === 'draft' && (subject !== editing.subject || body !== editing.body)
                    "
                    class="text-sm text-muted-foreground"
                >
                    {{ t('Save your changes before sending.', 'Guarda los cambios antes de enviar.') }}
                </p>
            </form>
            <section class="max-w-2xl divide-y rounded-lg border">
                <p v-if="!campaigns.length" class="p-4 text-sm text-muted-foreground">
                    {{ t('No drafts yet.', 'Todavía no hay borradores.') }}
                </p>
                <button
                    v-for="campaign in campaigns"
                    :key="campaign.id"
                    class="block w-full p-4 text-left hover:bg-muted"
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
            <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="submit('subscriber')">
                <h2 class="font-semibold">{{ t('Add subscriber', 'Añadir suscriptor') }}</h2>
                <label class="grid gap-1 text-sm"
                    >{{ t('Email', 'Correo electrónico')
                    }}<input
                        v-model="email"
                        type="email"
                        required
                        maxlength="254"
                        class="rounded-md border bg-background p-2"
                /></label>
                <label class="grid gap-1 text-sm"
                    >{{ t('Consent evidence', 'Evidencia de consentimiento')
                    }}<input
                        v-model="source"
                        required
                        maxlength="500"
                        class="rounded-md border bg-background p-2"
                        :placeholder="t('How and when was consent given?', '¿Cómo y cuándo dio su consentimiento?')"
                /></label>
                <label class="flex items-start gap-2 text-sm"
                    ><input v-model="confirmed" type="checkbox" required class="mt-1" />{{
                        t(
                            'I have permission to send this person newsletters.',
                            'Tengo permiso para enviar boletines a esta persona.',
                        )
                    }}</label
                >
                <Button type="submit" :disabled="busy" class="w-fit">{{
                    t('Add subscriber', 'Añadir suscriptor')
                }}</Button>
            </form>
            <section class="max-w-2xl divide-y rounded-lg border">
                <p v-if="!subscribers.length" class="p-4 text-sm text-muted-foreground">
                    {{ t('No subscribers yet.', 'Todavía no hay suscriptores.') }}
                </p>
                <div
                    v-for="subscriber in subscribers"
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
                        v-if="subscriber.status !== 'unsubscribed'"
                        size="sm"
                        variant="outline"
                        :disabled="busy"
                        @click="submit('subscriber', subscriber.id)"
                        >{{ t('Record unsubscribe', 'Registrar baja') }}</Button
                    >
                </div>
            </section>
        </template>
        <p class="text-xs text-muted-foreground">
            {{ t('Showing the latest 200 records.', 'Se muestran los 200 registros más recientes.') }}
        </p>
    </WorkspaceShell>
</template>
