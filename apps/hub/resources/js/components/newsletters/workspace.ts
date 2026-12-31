import { computed, inject, type InjectionKey, onScopeDispose, provide, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { router, useForm, usePage } from '@inertiajs/vue3';
import { type NewsletterTab, newsletterTabFromUrl } from '@/lib/application-navigation';
import { sequenceRunStatusKey as formatSequenceRunStatusKey } from '@/lib/newsletter-labels';
import {
    createDraftMemory,
    type DraftEdit,
    draftKey,
    type EditedCampaign,
    emptyDraft,
    hasUnsavedChanges,
} from '@/lib/newsletter-draft-memory';
import { type BodyFormat, cloneDocument, type NewsletterDocument, textToDocument } from '@/lib/newsletter-document';

export type Subscriber = {
    id: string;
    email: string;
    status: string;
    consent_source: string;
    consented_at: number;
    referral_code: string;
    referral_count: number;
};
export type Campaign = {
    id: string;
    subject: string;
    body: string;
    body_format: BodyFormat;
    body_document: NewsletterDocument | null;
    revision: number;
    state: string;
    sent: number;
    pending: number;
    uncertain: number;
    suppressed: number;
    failed: number;
    updated_at: number;
};
export type AnalyticsSummary = {
    subscribers: number;
    activeSubscribers: number;
    sent: number;
    pending: number;
    uncertain: number;
    failed: number;
    suppressed: number;
};
export type DeliverabilitySummary = { bounced: number; complained: number };
export type Publication = {
    id: string;
    name: string;
    description: string;
    accentColor: string;
    publicEnabled: boolean;
    /** The language its issues declare; null until an owner chooses one. */
    language: 'en' | 'es' | null;
};
export type Template = { id: string; name: string; subject: string; body: string; updatedAt: number };
export type Recommendation = {
    id: string;
    name: string;
    url: string;
    description: string;
    enabled: boolean;
};
export type ResendAccount = {
    configured: boolean;
    keyLastFour: string | null;
    domainCount: number;
    hasSenderOverride: boolean;
};
export type DomainRecord = {
    record: string;
    name: string;
    recordType: string;
    value: string;
    status: string;
    ttl: string | number | null;
    priority: number | null;
};
export type NewsletterDomain = {
    id: string;
    name: string;
    region: string;
    status: string;
    records: DomainRecord[];
    inUse: boolean;
};
export type NewsletterSender = {
    fromName: string;
    fromEmail: string;
    domainId: string;
    domainName: string;
    domainStatus: string;
};
export type Segment = {
    id: string;
    name: string;
    status: string | null;
    consentSource: string | null;
    subscriberCount: number;
};
export type Sequence = {
    id: string;
    name: string;
    trigger: string;
    status: 'draft' | 'active' | 'paused';
    stepCount: number;
    runCount: number;
};
export type SequenceStep = {
    id: string;
    sequenceId: string;
    position: number;
    kind: 'email' | 'wait';
    templateId: string | null;
    templateName: string | null;
    delayDays: number;
};
export type SequenceRun = {
    id: string;
    sequenceId: string;
    sequenceName: string;
    subscriberEmail: string;
    status: string;
    currentStep: number;
    startedAt: number;
    finishedAt: number | null;
};
export type SubscriberImportRowError = {
    row: number;
    email: string;
    reason: string;
};
export type SubscriberImportCounts = {
    total: number;
    eligible: number;
    imported: number;
    duplicateInFile: number;
    existingSubscriber: number;
    unsubscribed: number;
    globallySuppressed: number;
    nonSendableStatus: number;
    invalidEmail: number;
    processed: number;
};
export type SubscriberImportPreview = {
    importId: string;
    previewToken: string;
    fileName: string;
    headers: string[];
    emailColumn: string;
    statusColumn: string | null;
    counts: SubscriberImportCounts;
    rowErrors: SubscriberImportRowError[];
    expiresAt: number;
};
export type SubscriberImportJob = {
    id: string;
    status: 'previewed' | 'queued' | 'running' | 'completed' | 'failed' | 'expired';
    fileName: string;
    emailColumn: string;
    statusColumn: string | null;
    consentSource: string | null;
    counts: SubscriberImportCounts;
    /** The first 100 errors in a listing; `rowErrorCount` is the exact total. */
    rowErrors: SubscriberImportRowError[];
    rowErrorCount: number;
    createdAt: number;
    startedAt: number | null;
    finishedAt: number | null;
};
export type Paginated<T> = {
    data: T[];
    current_page: number;
    previous_page_url: string | null;
    next_page_url: string | null;
};

/** The props the `Newsletters` Inertia page receives from `newsletters::index`. */
export type NewsletterPageProps = {
    activeWorkspace: { id: string; name: string; role: string };
    publications: Publication[];
    activePublication: Publication;
    activeSegment: Segment | null;
    templates: Template[];
    segments: Segment[];
    recommendations: Recommendation[];
    resendAccount: ResendAccount;
    domains: NewsletterDomain[];
    sender: NewsletterSender | null;
    analytics: AnalyticsSummary;
    deliverability: DeliverabilitySummary;
    activeSegmentId: string | null;
    sequences: Sequence[];
    activeSequence: Sequence | null;
    activeSequenceId: string | null;
    sequenceSteps: SequenceStep[];
    sequenceRuns: SequenceRun[];
    mailDriver: string;
    csrfToken: string;
    subscribers: Paginated<Subscriber> | null;
    subscriberImports: SubscriberImportJob[];
    campaigns: Paginated<Campaign>;
};

// Browser memory only: during server rendering nothing is typed, so nothing is kept.
const draftMemory = typeof window === 'undefined' ? undefined : createDraftMemory();

/**
 * The state every Newsletters screen shares: the page props, the active tab from the URL, and the
 * forms whose requests block switching tab or publication while they run. The draft being written
 * and the campaign it edits live here together, so they are kept or dropped as one.
 */
export function createNewsletterWorkspace(props: NewsletterPageProps) {
    const { t: ti } = useI18n();
    const page = usePage();
    const path = '/w/' + props.activeWorkspace.id + '/newsletters';
    const tab = computed(() => newsletterTabFromUrl(page.url));
    const isOwner = computed(() => props.activeWorkspace.role === 'owner');
    const requestOptions = () => ({ headers: { 'X-CSRF-TOKEN': props.csrfToken }, preserveScroll: true });

    const campaignForm = useForm({
        subject: '',
        body: '',
        format: 'text' as BodyFormat,
        document: null as NewsletterDocument | null,
        revision: undefined as number | undefined,
    });
    const subscriberForm = useForm({ email: '', consent_source: '', confirmed: false });
    const sendForm = useForm({ revision: 0 });
    const actionForm = useForm({});
    const loadingItem = ref(false);
    const loadError = ref('');
    const busy = computed(
        () =>
            loadingItem.value ||
            campaignForm.processing ||
            subscriberForm.processing ||
            sendForm.processing ||
            actionForm.processing,
    );
    const editingCampaign = ref<EditedCampaign>();

    const currentDraftKey = () => draftKey(props.activeWorkspace.id, props.activePublication.id);
    const currentDraft = (): DraftEdit => ({
        editing: editingCampaign.value,
        subject: campaignForm.subject,
        body: campaignForm.body,
        format: campaignForm.format,
        document: campaignForm.document ?? undefined,
        revision: campaignForm.revision,
    });
    const campaignHasUnsavedChanges = computed(() => hasUnsavedChanges(currentDraft()));

    /** Puts a draft in the composer: an existing campaign to edit, or a new one. */
    function openDraft(draft: DraftEdit) {
        editingCampaign.value = draft.editing;
        campaignForm.subject = draft.subject;
        campaignForm.body = draft.body;
        campaignForm.format = draft.format;
        campaignForm.document = draft.document ?? null;
        campaignForm.revision = draft.revision;
        campaignForm.clearErrors();
    }

    function editCampaign(campaign?: EditedCampaign) {
        openDraft({
            editing: campaign,
            subject: campaign?.subject ?? '',
            body: campaign?.body ?? '',
            format: campaign?.body_format ?? 'text',
            // A copy, so editing blocks never changes the saved document the list shows.
            document: campaign?.body_document ? cloneDocument(campaign.body_document) : undefined,
            revision: campaign?.revision,
        });
    }

    /**
     * Turns the text being written into paragraph blocks, at the author's request. Nothing is
     * saved until they save, and a block issue is never turned back into text.
     */
    function useBlocks() {
        if (campaignForm.format === 'blocks') return;
        campaignForm.document = textToDocument(campaignForm.body);
        campaignForm.format = 'blocks';
    }

    openDraft(draftMemory?.recall(currentDraftKey()) ?? emptyDraft());
    watch(
        () => [
            editingCampaign.value,
            campaignForm.subject,
            campaignForm.body,
            campaignForm.format,
            campaignForm.document,
            campaignForm.revision,
        ],
        () => draftMemory?.remember(currentDraftKey(), currentDraft()),
        { deep: true },
    );

    let disposed = false;
    let itemRequestToken = 0;
    let activeItemController: AbortController | null = null;

    function cancelPendingItemFetch() {
        itemRequestToken += 1;
        activeItemController?.abort();
        activeItemController = null;
        loadingItem.value = false;
    }

    if (typeof window !== 'undefined') {
        const stopRouterStart = router.on('start', cancelPendingItemFetch);
        window.addEventListener('popstate', cancelPendingItemFetch);
        onScopeDispose(() => {
            disposed = true;
            cancelPendingItemFetch();
            stopRouterStart();
            window.removeEventListener('popstate', cancelPendingItemFetch);
        });
    } else {
        onScopeDispose(() => {
            disposed = true;
            cancelPendingItemFetch();
        });
    }

    // Any URL, workspace, or publication change invalidates in-flight on-demand body fetches.
    watch(() => [page.url, props.activeWorkspace.id, props.activePublication.id], cancelPendingItemFetch);

    // Switching publication keeps the page, so nothing typed for one publication may stay on screen
    // for the next one: its own unsaved draft comes back, and the other forms start empty.
    watch(
        () => props.activePublication.id,
        () => {
            openDraft(draftMemory?.recall(currentDraftKey()) ?? emptyDraft());
            subscriberForm.reset();
            loadError.value = '';
            clearErrors();
        },
    );

    /** Where a mutation posts so the server redirects back to the same screen and pages. */
    function mutationUrl(url: string, nextTab: NewsletterTab = tab.value) {
        const state = new URLSearchParams({
            publicationId: String(props.activePublication.id),
            subscribers_page: String(props.subscribers?.current_page ?? 1),
            campaigns_page: String(props.campaigns.current_page),
            tab: nextTab,
        });
        if (nextTab === 'subscribers' && props.activeSegmentId) {
            state.set('segmentId', String(props.activeSegmentId));
        }
        return `${url}?${state.toString()}`;
    }

    function tabUrl(next: NewsletterTab) {
        return `${path}?publicationId=${props.activePublication.id}&tab=${next}`;
    }

    function setTab(next: NewsletterTab) {
        if (busy.value || tab.value === next) return;
        router.get(
            path,
            {
                publicationId: String(props.activePublication.id),
                ...(next === 'subscribers' && props.activeSegmentId
                    ? { segmentId: String(props.activeSegmentId) }
                    : {}),
                subscribers_page: String(props.subscribers?.current_page ?? 1),
                campaigns_page: String(props.campaigns.current_page),
                tab: next,
            },
            { preserveState: true, preserveScroll: true },
        );
    }

    function postAction(url: string, nextTab: NewsletterTab, options?: { onFinish?: () => void }) {
        actionForm.post(mutationUrl(url, nextTab), {
            ...requestOptions(),
            onSuccess: () => actionForm.reset(),
            onFinish: options?.onFinish,
        });
    }

    /** The hosted signup form of the active publication. */
    const publicFormUrl = computed(
        () => `/newsletters/subscribe/${props.activeWorkspace.id}?publicationId=${props.activePublication.id}`,
    );

    function updateSequenceStatus(sequence: Sequence, status: 'active' | 'paused') {
        router.post(mutationUrl(path + `/sequences/${sequence.id}/status`, 'workflows'), { status }, requestOptions());
    }

    async function fetchScopedItem<T>(url: string, httpErrorKey: string, networkErrorKey: string): Promise<T | null> {
        if (busy.value || disposed) return null;
        const token = ++itemRequestToken;
        const controller = new AbortController();
        activeItemController = controller;
        const expectedWorkspaceId = props.activeWorkspace.id;
        const expectedPublicationId = props.activePublication.id;
        const expectedUrl = page.url;
        const isCurrent = () =>
            !disposed &&
            token === itemRequestToken &&
            !controller.signal.aborted &&
            props.activeWorkspace.id === expectedWorkspaceId &&
            props.activePublication.id === expectedPublicationId &&
            page.url === expectedUrl;

        loadingItem.value = true;
        loadError.value = '';
        try {
            const response = await fetch(url, {
                headers: { Accept: 'application/json' },
                signal: controller.signal,
            });
            if (!isCurrent()) return null;
            if (!response.ok) {
                loadError.value = ti(httpErrorKey);
                return null;
            }
            const data = (await response.json()) as T;
            if (!isCurrent()) return null;
            return data;
        } catch {
            if (!isCurrent()) return null;
            loadError.value = ti(networkErrorKey);
            return null;
        } finally {
            if (activeItemController === controller) {
                activeItemController = null;
            }
            if (token === itemRequestToken) {
                loadingItem.value = false;
            }
        }
    }

    async function fetchCampaignContent(campaignId: string): Promise<EditedCampaign | null> {
        const query = new URLSearchParams({ publicationId: String(props.activePublication.id) });
        return fetchScopedItem<EditedCampaign>(
            `${path}/campaigns/${campaignId}/content?${query.toString()}`,
            'newsletters.errors.loadIssue',
            'newsletters.errors.loadIssueNetwork',
        );
    }

    async function fetchTemplate(templateId: string): Promise<Template | null> {
        const query = new URLSearchParams({ publicationId: String(props.activePublication.id) });
        return fetchScopedItem<Template>(
            `${path}/templates/${templateId}?${query.toString()}`,
            'newsletters.errors.loadTemplate',
            'newsletters.errors.loadTemplateNetwork',
        );
    }

    function clearErrors() {
        campaignForm.clearErrors();
        subscriberForm.clearErrors();
        sendForm.clearErrors();
        actionForm.clearErrors();
    }

    return {
        props,
        path,
        tab,
        isOwner,
        busy,
        loadError,
        campaignForm,
        subscriberForm,
        sendForm,
        actionForm,
        editingCampaign,
        campaignHasUnsavedChanges,
        editCampaign,
        fetchCampaignContent,
        fetchTemplate,
        useBlocks,
        requestOptions,
        mutationUrl,
        tabUrl,
        setTab,
        postAction,
        publicFormUrl,
        updateSequenceStatus,
        clearErrors,
    };
}

export function sequenceRunStatusKey(status: string) {
    return formatSequenceRunStatusKey(status);
}

export function sequenceStatusKey(status: Sequence['status']) {
    const keys: Record<Sequence['status'], string> = {
        draft: 'newsletters.sequences.status.draft',
        active: 'newsletters.sequences.status.active',
        paused: 'newsletters.sequences.status.paused',
    };
    return keys[status];
}

export type NewsletterWorkspace = ReturnType<typeof createNewsletterWorkspace>;

const workspaceKey: InjectionKey<NewsletterWorkspace> = Symbol('newsletter-workspace');

export function provideNewsletterWorkspace(workspace: NewsletterWorkspace) {
    provide(workspaceKey, workspace);
}

export function useNewsletterWorkspace(): NewsletterWorkspace {
    const workspace = inject(workspaceKey);
    if (!workspace) throw new Error('Newsletter screens render inside the Newsletters page.');
    return workspace;
}
