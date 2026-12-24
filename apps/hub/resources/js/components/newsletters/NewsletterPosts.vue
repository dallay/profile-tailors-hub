<script setup lang="ts">
import { computed, nextTick, ref, toRefs, useId } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import { blockProblems, fitsInBlocks, isDocumentReady, maxBlocks } from '@/lib/newsletter-document';
import type { EditedCampaign } from '@/lib/newsletter-draft-memory';
import NewsletterBlockEditor from './NewsletterBlockEditor.vue';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { campaignForm, sendForm, busy, isOwner, tab, path, mutationUrl, requestOptions, clearErrors } = workspace;
const { editingCampaign: editing, campaignHasUnsavedChanges, editCampaign, useBlocks } = workspace;
const composerId = useId();
const showBlockProblems = ref(false);
/** A problem with the whole document rather than one block, such as too many paragraphs. */
const documentError = ref('');
/** The server renders the document and is the only judge of its size; it reports it on `document`. */
const sizeError = computed(() =>
    (campaignForm.errors as { document?: string }).document
        ? t(
              'This issue is over 100,000 bytes as plain text or email HTML. Shorten it and save again.',
              'Esta edición supera los 100.000 bytes como texto plano o HTML de correo. Acórtala y vuelve a guardar.',
          )
        : '',
);
const blockLimitMessage = () =>
    t(
        `A block issue holds up to ${maxBlocks} blocks. Join or shorten paragraphs first; nothing was changed.`,
        `Una edición en bloques admite hasta ${maxBlocks} bloques. Une o acorta párrafos primero; no se cambió nada.`,
    );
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
    showBlockProblems.value = false;
    documentError.value = '';
    editCampaign(campaign);
}

async function chooseBlocks() {
    if (busy.value) return;
    // Converting never cuts text: if it would not fit, the text editor stays as it is.
    if (!fitsInBlocks(campaignForm.body)) {
        documentError.value = blockLimitMessage();
        return;
    }
    documentError.value = '';
    useBlocks();
    await nextTick();
    document.getElementById(`${composerId}-blocks`)?.focus();
}

async function saveCampaign() {
    if (campaignForm.format === 'blocks') {
        const blocks = campaignForm.document?.blocks ?? [];
        if (blocks.length < 1 || blocks.length > maxBlocks) {
            documentError.value = blockLimitMessage();
            return;
        }
        if (!campaignForm.document || !isDocumentReady(campaignForm.document)) {
            showBlockProblems.value = true;
            const first = campaignForm.document?.blocks.findIndex((block) => blockProblems(block).length > 0) ?? -1;
            await nextTick();
            document
                .querySelectorAll<HTMLElement>('[data-testid="newsletter-block"]')
                [first]?.querySelector<HTMLElement>('input, textarea')
                ?.focus();
            return;
        }
    } else if (!isCampaignBodyWithinByteLimit(campaignForm.body)) return;
    campaignForm.post(
        mutationUrl(
            path + '/campaigns' + (editing.value ? '/' + editing.value.id : ''),
            editing.value ? tab.value : 'drafts',
        ),
        {
            ...requestOptions(),
            onSuccess: () => {
                showBlockProblems.value = false;
                documentError.value = '';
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
        <template v-if="campaignForm.format === 'text'">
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
            <div class="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    :disabled="busy || editing?.state === 'queued'"
                    :aria-describedby="`${composerId}-blocks-help`"
                    @click="chooseBlocks"
                    >{{ t('Use blocks', 'Usar bloques') }}</Button
                >
                <span :id="`${composerId}-blocks-help`">{{
                    t(
                        'Turns each paragraph into a block. Nothing changes until you save, and a block issue stays in blocks.',
                        'Convierte cada párrafo en un bloque. No cambia nada hasta que guardes, y una edición en bloques se queda en bloques.',
                    )
                }}</span>
            </div>
        </template>
        <div v-else-if="campaignForm.document" :id="`${composerId}-blocks`" tabindex="-1" class="outline-none">
            <NewsletterBlockEditor
                v-model="campaignForm.document"
                :disabled="busy || editing?.state === 'queued'"
                :show-problems="showBlockProblems"
            />
        </div>
        <p v-if="documentError || sizeError" role="alert" class="text-sm text-destructive">
            {{ documentError || sizeError }}
        </p>
        <div class="flex gap-2">
            <Button type="submit" :disabled="busy || editing?.state === 'queued'">{{
                t('Save draft', 'Guardar borrador')
            }}</Button
            ><Button
                v-if="isOwner && editing && editing.state === 'draft'"
                type="button"
                variant="outline"
                :disabled="busy || campaignHasUnsavedChanges"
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
            v-if="editing && editing.state === 'draft' && campaignHasUnsavedChanges"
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
