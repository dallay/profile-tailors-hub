<script lang="ts" setup>
import { computed, nextTick, ref, toRefs, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import { Link, router } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import { blockProblems, fitsInBlocks, isDocumentReady, maxBlocks } from '@/lib/newsletter-document';
import type { EditedCampaign } from '@/lib/newsletter-draft-memory';
import NewsletterBlockEditor from './NewsletterBlockEditor.vue';
import { useNewsletterWorkspace } from './workspace';

const { t: ti } = useI18n();
const workspace = useNewsletterWorkspace();
const { campaignForm, busy, isOwner, tab, path, mutationUrl, requestOptions, clearErrors } = workspace;
const {
    editingCampaign: editing,
    campaignHasUnsavedChanges,
    editCampaign,
    fetchCampaignContent,
    useBlocks,
} = workspace;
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

const pendingCampaign = ref<EditedCampaign | null>(null);

async function loadCampaignForEdit(campaign: EditedCampaign) {
    if (busy.value) return;
    const loaded = await fetchCampaignContent(campaign.id);
    if (!loaded) return;
    editCampaign(loaded);
}

async function edit(campaign?: EditedCampaign) {
    if (busy.value) return;
    showBlockProblems.value = false;
    documentError.value = '';
    if (!campaign) {
        editCampaign();
        return;
    }
    if (campaignHasUnsavedChanges.value && editing.value?.id !== campaign.id) {
        pendingCampaign.value = campaign;
        return;
    }
    await loadCampaignForEdit(campaign);
}

function confirmDiscardAndEdit() {
    const campaign = pendingCampaign.value;
    if (!campaign || busy.value) return;
    pendingCampaign.value = null;
    void loadCampaignForEdit(campaign);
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

// Sending is an owner action that starts with the server's review; the server enforces both.
function review(campaign: EditedCampaign) {
    if (busy.value) return;
    router.visit(`${path}/campaigns/${campaign.id}/review`);
}
</script>

<template>
    <form class="grid max-w-2xl gap-3 rounded-lg border p-4" @submit.prevent="saveCampaign">
        <h2 class="font-semibold">{{ campaignHeading }}</h2>
        <label class="grid gap-1 text-sm"
            >{{ t('Subject', 'Asunto')
            }}<input
                v-model="campaignForm.subject"
                :disabled="busy"
                class="rounded-md border bg-background p-2"
                maxlength="200"
                required
        /></label>
        <p v-if="campaignForm.errors.subject" class="text-sm text-destructive" role="alert">
            {{ campaignForm.errors.subject }}
        </p>
        <template v-if="campaignForm.format === 'text'">
            <label class="grid gap-1 text-sm"
                >{{ t('Content', 'Contenido')
                }}<textarea
                    v-model="campaignForm.body"
                    :disabled="busy"
                    class="rounded-md border bg-background p-2"
                    required
                    rows="7"
                />
            </label>
            <p v-if="campaignBodyError || campaignForm.errors.body" class="text-sm text-destructive" role="alert">
                {{ campaignBodyError || campaignForm.errors.body }}
            </p>
            <div class="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
                <Button
                    :aria-describedby="`${composerId}-blocks-help`"
                    :disabled="busy || editing?.state === 'queued'"
                    size="sm"
                    type="button"
                    variant="outline"
                    @click="chooseBlocks"
                    >{{ t('Use blocks', 'Usar bloques') }}
                </Button>
                <span :id="`${composerId}-blocks-help`">{{
                    t(
                        'Turns each paragraph into a block. Nothing changes until you save, and a block issue stays in blocks.',
                        'Convierte cada párrafo en un bloque. No cambia nada hasta que guardes, y una edición en bloques se queda en bloques.',
                    )
                }}</span>
            </div>
        </template>
        <div v-else-if="campaignForm.document" :id="`${composerId}-blocks`" class="outline-none" tabindex="-1">
            <NewsletterBlockEditor
                v-model="campaignForm.document"
                :disabled="busy || editing?.state === 'queued'"
                :show-problems="showBlockProblems"
            />
        </div>
        <p v-if="documentError || sizeError" class="text-sm text-destructive" role="alert">
            {{ documentError || sizeError }}
        </p>
        <div class="flex gap-2">
            <Button :disabled="busy || editing?.state === 'queued'" type="submit"
                >{{ t('Save draft', 'Guardar borrador') }}
            </Button>
            <Button
                v-if="isOwner && editing && editing.state === 'draft'"
                :disabled="busy || campaignHasUnsavedChanges"
                type="button"
                variant="outline"
                @click="review(editing)"
                >{{ t('Review and send', 'Revisar y enviar') }}
            </Button>
            <Button
                v-if="editing || campaignHasUnsavedChanges"
                :disabled="busy"
                type="button"
                variant="outline"
                @click="edit()"
                >{{ editing ? t('Cancel', 'Cancelar') : t('Discard', 'Descartar') }}
            </Button>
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
            <button :disabled="busy" class="block min-w-0 flex-1 p-4 text-left" @click="edit(campaign)">
                <span class="font-medium">{{ campaign.subject }}</span
                ><span class="block text-sm text-muted-foreground"
                    >{{ campaign.state === 'queued' ? t('Queued', 'En cola') : t('Draft', 'Borrador')
                    }}<template v-if="campaign.state === 'queued'">
                        · {{ campaign.sent }} {{ t('accepted for delivery', 'aceptados para entrega') }} ·
                        {{ campaign.pending }} {{ t('pending', 'pendientes') }} · {{ campaign.uncertain }}
                        {{ t('uncertain', 'inciertos') }} · {{ campaign.failed }} {{ t('failed', 'fallidos') }} ·
                        {{ campaign.suppressed }}
                        {{ t('suppressed', 'excluidos') }}</template
                    >
                    · {{ new Date(campaign.updated_at * 1000).toLocaleString() }}</span
                >
            </button>
            <Link
                :aria-disabled="busy"
                :aria-label="`${t('Details', 'Detalles')}: ${campaign.subject}`"
                :href="`${path}/campaigns/${campaign.id}`"
                :on-before="() => !busy"
                class="shrink-0 p-4 text-sm text-brand-red-text underline-offset-4 hover:underline aria-disabled:opacity-50"
                >{{ t('Details', 'Detalles') }}
            </Link>
        </div>
    </section>
    <nav
        v-if="campaigns.previous_page_url || campaigns.next_page_url"
        :aria-label="
            tab === 'drafts' ? t('Draft pages', 'Páginas de borradores') : t('Issue pages', 'Páginas de ediciones')
        "
        class="flex max-w-2xl justify-between"
    >
        <Link
            v-if="campaigns.previous_page_url"
            :href="campaigns.previous_page_url"
            class="text-brand-red-text underline"
            preserve-state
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
            class="text-brand-red-text underline"
            preserve-state
        >
            {{ tab === 'drafts' ? t('More drafts', 'Más borradores') : t('More issues', 'Más ediciones') }}
        </Link>
    </nav>
    <ConfirmActionDialog
        :busy="busy"
        :confirm-label="ti('newsletters.posts.confirmDiscardAction')"
        :description="ti('newsletters.posts.confirmDiscardChanges')"
        :open="Boolean(pendingCampaign)"
        :title="ti('newsletters.posts.confirmDiscardTitle')"
        confirm-variant="destructive"
        @cancel="pendingCampaign = null"
        @confirm="confirmDiscardAndEdit"
        @update:open="(value) => !value && (pendingCampaign = null)"
    />
</template>
