<script setup lang="ts">
import { computed, toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import type { EditedCampaign } from '@/lib/newsletter-draft-memory';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { campaignForm, sendForm, busy, isOwner, tab, path, mutationUrl, requestOptions, clearErrors } = workspace;
const { editingCampaign: editing, campaignHasUnsavedChanges, editCampaign } = workspace;
const { campaigns } = toRefs(workspace.props);
const campaignHeading = computed(() =>
    editing.value
        ? t('Edit issue', 'Editar edición')
        : tab.value === 'drafts'
          ? t('New draft', 'Nuevo borrador')
          : t('New issue', 'Nueva edición'),
);
const campaignEmptyState = computed(() =>
    tab.value === 'drafts'
        ? t('No drafts yet.', 'Todavía no hay borradores.')
        : t('No issues yet.', 'Todavía no hay ediciones.'),
);
const campaignBodyError = computed(() =>
    isCampaignBodyWithinByteLimit(campaignForm.body)
        ? undefined
        : t('Content must be 100,000 UTF-8 bytes or less.', 'El contenido no puede superar 100.000 bytes UTF-8.'),
);

function edit(campaign?: EditedCampaign) {
    if (busy.value) return;
    editCampaign(campaign);
}

function saveCampaign() {
    if (!isCampaignBodyWithinByteLimit(campaignForm.body)) return;
    campaignForm.post(
        mutationUrl(
            path + '/campaigns' + (editing.value ? '/' + editing.value.id : ''),
            editing.value ? tab.value : 'drafts',
        ),
        {
            ...requestOptions(),
            onSuccess: () => {
                editCampaign();
                clearErrors();
            },
        },
    );
}

// Sending to the subscriber list is an owner action; the server enforces it as well.
function send(campaign: EditedCampaign) {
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
    sendForm.post(mutationUrl(path + '/campaigns/' + campaign.id + '/send', 'issues'), {
        ...requestOptions(),
        onSuccess: () => {
            editCampaign();
            clearErrors();
        },
    });
}
</script>

<template>
    <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="saveCampaign">
        <h2 class="font-semibold">{{ campaignHeading }}</h2>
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
                :disabled="busy || campaignForm.subject !== editing.subject || campaignForm.body !== editing.body"
                @click="send(editing)"
                >{{ t('Send issue', 'Enviar edición') }}</Button
            ><Button
                v-if="editing || campaignHasUnsavedChanges"
                type="button"
                variant="outline"
                :disabled="busy"
                @click="edit()"
                >{{ editing ? t('Cancel', 'Cancelar') : t('Discard', 'Descartar') }}</Button
            >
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
            {{ campaignEmptyState }}
        </p>
        <div v-for="campaign in campaigns.data" :key="campaign.id" class="flex items-start gap-2 hover:bg-muted">
            <button class="block min-w-0 flex-1 p-4 text-left" :disabled="busy" @click="edit(campaign)">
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
            <Link
                :href="`${path}/campaigns/${campaign.id}`"
                class="shrink-0 p-4 text-sm text-primary underline-offset-4 hover:underline aria-disabled:opacity-50"
                :aria-label="`${t('Details', 'Detalles')}: ${campaign.subject}`"
                :aria-disabled="busy"
                :on-before="() => !busy"
                >{{ t('Details', 'Detalles') }}</Link
            >
        </div>
    </section>
    <nav
        v-if="campaigns.previous_page_url || campaigns.next_page_url"
        class="flex max-w-2xl justify-between"
        :aria-label="
            tab === 'drafts' ? t('Draft pages', 'Páginas de borradores') : t('Issue pages', 'Páginas de ediciones')
        "
    >
        <Link
            v-if="campaigns.previous_page_url"
            :href="campaigns.previous_page_url"
            preserve-state
            class="text-primary underline"
        >
            {{
                tab === 'drafts'
                    ? t('Previous drafts', 'Borradores anteriores')
                    : t('Previous issues', 'Ediciones anteriores')
            }}
        </Link>
        <span v-else />
        <Link
            v-if="campaigns.next_page_url"
            :href="campaigns.next_page_url"
            preserve-state
            class="text-primary underline"
        >
            {{ tab === 'drafts' ? t('More drafts', 'Más borradores') : t('More issues', 'Más ediciones') }}
        </Link>
    </nav>
</template>
