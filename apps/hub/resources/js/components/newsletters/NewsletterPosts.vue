<script lang="ts" setup>
import { computed, nextTick, ref, toRefs, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import { Link, router } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { isCampaignBodyWithinByteLimit } from '@/lib/newsletter-validation';
import { blockProblems, fitsInBlocks, isDocumentReady, maxBlocks } from '@/lib/newsletter-document';
import type { EditedCampaign } from '@/lib/newsletter-draft-memory';
import NewsletterBlockEditor from './NewsletterBlockEditor.vue';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { t } = useI18n();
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
    (campaignForm.errors as { document?: string }).document ? t('newsletters.posts.sizeError') : '',
);
const blockLimitMessage = () => t('newsletters.posts.blockLimit', { max: maxBlocks });
const { campaigns } = toRefs(workspace.props);
const campaignHeading = computed(() =>
    editing.value
        ? t('newsletters.posts.editIssue')
        : tab.value === 'drafts'
          ? t('newsletters.posts.newDraft')
          : t('newsletters.posts.newIssue'),
);
const campaignEmptyState = computed(() =>
    tab.value === 'drafts' ? t('newsletters.posts.noDrafts') : t('newsletters.posts.noIssues'),
);
const campaignBodyError = computed(() =>
    isCampaignBodyWithinByteLimit(campaignForm.body) ? undefined : t('newsletters.posts.bodySizeError'),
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
        <Field :data-invalid="campaignForm.errors.subject ? 'true' : undefined">
            <FieldLabel :for="`${composerId}-subject`" :text="t('newsletters.posts.subject')" />
            <Input
                :id="`${composerId}-subject`"
                v-model="campaignForm.subject"
                :aria-invalid="Boolean(campaignForm.errors.subject)"
                :disabled="busy"
                maxlength="200"
                required
            />
            <FieldError v-if="campaignForm.errors.subject" :errors="[campaignForm.errors.subject]" />
        </Field>
        <template v-if="campaignForm.format === 'text'">
            <Field :data-invalid="campaignBodyError || campaignForm.errors.body ? 'true' : undefined">
                <FieldLabel :for="`${composerId}-body`" :text="t('newsletters.posts.content')" />
                <Textarea
                    :id="`${composerId}-body`"
                    v-model="campaignForm.body"
                    :aria-invalid="Boolean(campaignBodyError || campaignForm.errors.body)"
                    :disabled="busy"
                    required
                    rows="7"
                />
                <FieldError
                    v-if="campaignBodyError || campaignForm.errors.body"
                    :errors="[campaignBodyError || campaignForm.errors.body]"
                />
            </Field>
            <div class="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
                <Button
                    :aria-describedby="`${composerId}-blocks-help`"
                    :disabled="busy || editing?.state === 'queued'"
                    size="sm"
                    type="button"
                    variant="outline"
                    @click="chooseBlocks"
                    >{{ t('newsletters.posts.useBlocks') }}
                </Button>
                <span :id="`${composerId}-blocks-help`">{{ t('newsletters.posts.useBlocksDescription') }}</span>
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
                >{{ t('newsletters.posts.saveDraft') }}
            </Button>
            <Button
                v-if="isOwner && editing && editing.state === 'draft'"
                :disabled="busy || campaignHasUnsavedChanges"
                type="button"
                variant="outline"
                @click="review(editing)"
                >{{ t('newsletters.posts.reviewAndSend') }}
            </Button>
            <Button
                v-if="editing || campaignHasUnsavedChanges"
                :disabled="busy"
                type="button"
                variant="outline"
                @click="edit()"
                >{{ editing ? t('newsletters.posts.cancel') : t('newsletters.posts.discard') }}
            </Button>
        </div>
        <p
            v-if="editing && editing.state === 'draft' && campaignHasUnsavedChanges"
            class="text-sm text-muted-foreground"
        >
            {{ t('newsletters.posts.saveBeforeSending') }}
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
                    >{{ campaign.state === 'queued' ? t('newsletters.posts.queued') : t('newsletters.posts.draft')
                    }}<template v-if="campaign.state === 'queued'">
                        ·
                        {{
                            t('newsletters.posts.deliveryCounts', {
                                sent: campaign.sent,
                                pending: campaign.pending,
                                uncertain: campaign.uncertain,
                                failed: campaign.failed,
                                suppressed: campaign.suppressed,
                            })
                        }}</template
                    >
                    · {{ new Date(campaign.updated_at * 1000).toLocaleString() }}</span
                >
            </button>
            <Link
                :aria-disabled="busy"
                :aria-label="t('newsletters.posts.detailsLabel', { subject: campaign.subject })"
                :href="`${path}/campaigns/${campaign.id}`"
                :on-before="() => !busy"
                class="shrink-0 p-4 text-sm text-brand-red-text underline-offset-4 hover:underline aria-disabled:opacity-50"
                >{{ t('newsletters.posts.details') }}
            </Link>
        </div>
    </section>
    <nav
        v-if="campaigns.previous_page_url || campaigns.next_page_url"
        :aria-label="tab === 'drafts' ? t('newsletters.posts.draftPages') : t('newsletters.posts.issuePages')"
        class="flex max-w-2xl justify-between"
    >
        <Link
            v-if="campaigns.previous_page_url"
            :href="campaigns.previous_page_url"
            class="text-brand-red-text underline"
            preserve-state
        >
            {{ tab === 'drafts' ? t('newsletters.posts.previousDrafts') : t('newsletters.posts.previousIssues') }}
        </Link>
        <span v-else />
        <Link
            v-if="campaigns.next_page_url"
            :href="campaigns.next_page_url"
            class="text-brand-red-text underline"
            preserve-state
        >
            {{ tab === 'drafts' ? t('newsletters.posts.moreDrafts') : t('newsletters.posts.moreIssues') }}
        </Link>
    </nav>
    <ConfirmActionDialog
        :busy="busy"
        :confirm-label="t('newsletters.posts.confirmDiscardAction')"
        :description="t('newsletters.posts.confirmDiscardChanges')"
        :open="Boolean(pendingCampaign)"
        :title="t('newsletters.posts.confirmDiscardTitle')"
        confirm-variant="destructive"
        @cancel="pendingCampaign = null"
        @confirm="confirmDiscardAndEdit"
        @update:open="(value) => !value && (pendingCampaign = null)"
    />
</template>
