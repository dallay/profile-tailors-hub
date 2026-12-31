<script lang="ts" setup>
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { router } from '@inertiajs/vue3';
import ActionEmptyState, { type EmptyStateAction } from '@/components/ActionEmptyState.vue';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import DateTimePicker from '@/components/DateTimePicker.vue';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { message, post, RequestError } from '@/lib/workspace-requests';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { normalizeLinkSlug } from '@/lib/link-slug';

type ShortLink = {
    id: string;
    slug: string;
    destination: string;
    collection_id: string | null;
    collection_name: string | null;
    archived: boolean;
    expires_at: number | null;
    clicks: number;
    revision: number;
};
type LinkCollection = { id: string; name: string; linkCount: number };
type LinkAnalytics = {
    totalLinks: number;
    activeLinks: number;
    archivedLinks: number;
    totalClicks: number;
};
type TopLink = {
    id: string;
    slug: string;
    destination: string;
    clicks: number;
    archived: boolean;
    expiresAt: number | null;
};
type LinkDomain = {
    id: string;
    name: string;
    status: 'pending' | 'verified';
    verificationHost: string;
    verificationToken: string | null;
    createdAt: number;
    verifiedAt: number | null;
};
const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    links: ShortLink[];
    collections: LinkCollection[];
    domains: LinkDomain[];
    analytics: LinkAnalytics;
    topLinks: TopLink[];
    cnameTarget: string | null;
    defaultDomainId: string | null;
    view: 'short-links' | 'domains' | 'collections' | 'preferences' | 'analytics';
    csrfToken: string;
    publicUrl: string | null;
}>();
const { t: tr, locale } = useI18n();
const open = ref(false),
    busy = ref(false),
    error = ref(''),
    slug = ref(''),
    destination = ref(''),
    expiry = ref('');
const selected = ref<ShortLink>();
const collectionId = ref('');
const isOwner = computed(() => props.activeWorkspace.role === 'owner');
const domainDialog = ref(false);
const domainName = ref('');
const domainError = ref('');
const domainMessage = ref('');
const domainBusy = ref(false);
const collectionDialog = ref(false);
const collectionName = ref('');
const collectionError = ref('');
const collectionBusy = ref(false);
const pendingDelete = ref<
    { kind: 'domain'; domain: LinkDomain } | { kind: 'collection'; collection: LinkCollection } | null
>(null);
const confirmDialog = computed(() => {
    if (!pendingDelete.value) return null;
    if (pendingDelete.value.kind === 'domain') {
        return {
            title: tr('common.confirm.links.deleteDomainTitle', { name: pendingDelete.value.domain.name }),
            description: tr('common.confirm.links.deleteDomainDescription'),
            confirmLabel: tr('common.confirm.links.deleteDomainConfirm'),
        };
    }
    return {
        title: tr('common.confirm.links.deleteCollectionTitle', { name: pendingDelete.value.collection.name }),
        description: tr('common.confirm.links.deleteCollectionDescription'),
        confirmLabel: tr('common.confirm.links.deleteCollectionConfirm'),
    };
});
const defaultDomainChoice = ref(String(props.defaultDomainId ?? ''));
const preferenceMessage = ref('');
const preferenceBusy = ref(false);
watch(
    () => props.defaultDomainId,
    (id) => {
        defaultDomainChoice.value = String(id ?? '');
    },
);
const shortName = computed(() => normalizeLinkSlug(slug.value));
const path = '/w/' + props.activeWorkspace.id + '/links';
const domainEmptyActions = computed<EmptyStateAction[]>(() =>
    isOwner.value
        ? [
              {
                  label: tr('links.domains.add'),
                  onClick: () => (domainDialog.value = true),
              },
          ]
        : [],
);
const collectionEmptyActions = computed<EmptyStateAction[]>(() =>
    isOwner.value ? [{ label: tr('links.collections.create'), onClick: () => (collectionDialog.value = true) }] : [],
);
const analyticsEmptyActions = computed<EmptyStateAction[]>(() => [
    { label: tr('links.analytics.create'), href: `${path}?view=short-links` },
]);
const shortLinksEmptyActions = computed<EmptyStateAction[]>(() => [
    { label: tr('links.shortLinks.createFirst'), onClick: () => edit() },
]);
function edit(link?: ShortLink) {
    selected.value = link;
    slug.value = link?.slug ?? '';
    destination.value = link?.destination ?? '';
    collectionId.value = String(link?.collection_id ?? '');
    expiry.value = link?.expires_at ? new Date(link.expires_at * 1000).toISOString().slice(0, 16) : '';
    error.value = '';
    open.value = true;
}

async function submit(action = 'save') {
    if (busy.value) return;
    error.value = '';
    if (
        action === 'save' &&
        !selected.value &&
        (shortName.value.length < 3 || shortName.value.length > 64 || shortName.value === 'up')
    ) {
        error.value = tr('links.shortLinks.invalidName');
        return;
    }
    busy.value = true;
    try {
        const data: Record<string, string | number | boolean | null> = { action };
        if (selected.value) data.revision = selected.value.revision;
        if (action === 'save') {
            data.destination = destination.value;
            data.collection_id = collectionId.value ? collectionId.value : null;
            if (!selected.value) data.slug = shortName.value;
            if (expiry.value) data.expires_at = Math.floor(new Date(expiry.value + 'Z').getTime() / 1000);
        }
        await post(path + (selected.value ? '/' + selected.value.id : ''), data, props.csrfToken);
        open.value = false;
        router.reload({ only: ['links', 'collections'] });
    } catch (reason) {
        if (reason instanceof RequestError && reason.status === 409) {
            error.value = selected.value ? tr('links.shortLinks.changed') : tr('links.shortLinks.nameTaken');
        } else if (reason instanceof RequestError && reason.status === 422) {
            error.value = tr('links.shortLinks.invalidDestination');
        } else {
            error.value = tr('links.shortLinks.saveError');
        }
    } finally {
        busy.value = false;
    }
}

function address(link: ShortLink) {
    return props.publicUrl?.replace(/\/$/, '') + '/' + link.slug;
}

function linkStatus(link: ShortLink) {
    return link.archived
        ? tr('links.shortLinks.status.archived')
        : link.expires_at && link.expires_at * 1000 <= Date.now()
          ? tr('links.shortLinks.status.expired')
          : tr('links.shortLinks.status.active');
}

function domainStatusLabel(status: string) {
    if (status === 'verified') return tr('links.domains.status.verified');
    if (status === 'pending') return tr('links.domains.status.pending');
    return tr('links.domains.status.needsAttention', { status: status.replaceAll('_', ' ') });
}

async function createDomain() {
    if (domainBusy.value || !isOwner.value) return;
    domainError.value = '';
    domainBusy.value = true;
    try {
        await post(path + '/domains', { name: domainName.value }, props.csrfToken);
        domainDialog.value = false;
        domainName.value = '';
        domainMessage.value = tr('links.domains.created');
        await router.reload({ only: ['domains'] });
    } catch (reason) {
        domainError.value = message(reason);
    } finally {
        domainBusy.value = false;
    }
}

async function verifyDomain(domain: LinkDomain) {
    domainBusy.value = true;
    domainError.value = '';
    try {
        const result = await post<{ verified: boolean }>(path + `/domains/${domain.id}/verify`, {}, props.csrfToken);
        domainMessage.value = result.verified ? tr('links.domains.verified') : tr('links.domains.txtNotFound');
        await router.reload({ only: ['domains'] });
    } catch (reason) {
        domainError.value = message(reason);
    } finally {
        domainBusy.value = false;
    }
}

async function deleteDomain(domain: LinkDomain) {
    if (domainBusy.value || !isOwner.value) return;
    domainBusy.value = true;
    domainError.value = '';
    try {
        await post(path + `/domains/${domain.id}/delete`, {}, props.csrfToken);
        domainMessage.value = tr('links.domains.removed');
        await router.reload({ only: ['domains'] });
    } catch (reason) {
        domainError.value = message(reason);
    } finally {
        domainBusy.value = false;
    }
}

async function createCollection() {
    if (collectionBusy.value || !isOwner.value) return;
    collectionBusy.value = true;
    collectionError.value = '';
    try {
        await post(path + '/collections', { name: collectionName.value }, props.csrfToken);
        collectionDialog.value = false;
        collectionName.value = '';
        await router.reload({ only: ['collections'] });
    } catch (reason) {
        collectionError.value = message(reason);
    } finally {
        collectionBusy.value = false;
    }
}

async function deleteCollection(collection: LinkCollection) {
    if (collectionBusy.value || !isOwner.value) return;
    collectionBusy.value = true;
    collectionError.value = '';
    try {
        await post(path + `/collections/${collection.id}/delete`, {}, props.csrfToken);
        await router.reload({ only: ['collections', 'links'] });
    } catch (reason) {
        collectionError.value = message(reason);
    } finally {
        collectionBusy.value = false;
    }
}

async function confirmDelete() {
    const target = pendingDelete.value;
    if (!target || domainBusy.value || collectionBusy.value) return;
    try {
        if (target.kind === 'domain') {
            await deleteDomain(target.domain);
        } else {
            await deleteCollection(target.collection);
        }
    } finally {
        pendingDelete.value = null;
    }
}

async function savePreferences() {
    if (preferenceBusy.value || !isOwner.value) return;
    preferenceBusy.value = true;
    preferenceMessage.value = '';
    try {
        await post(
            path + '/preferences',
            {
                default_domain_id: defaultDomainChoice.value ? defaultDomainChoice.value : null,
            },
            props.csrfToken,
        );
        preferenceMessage.value = tr('links.preferences.saved');
        await router.reload({ only: ['defaultDomainId', 'publicUrl'] });
    } catch (reason) {
        preferenceMessage.value = message(reason);
    } finally {
        preferenceBusy.value = false;
    }
}
</script>
<template>
    <WorkspaceShell :title="tr('links.title')">
        <template #toolbar>
            <Button v-if="view === 'short-links'" size="sm" @click="edit()"
                >{{ tr('links.shortLinks.create') }}
            </Button>
            <Button v-else-if="view === 'domains' && isOwner" size="sm" @click="domainDialog = true"
                >{{ tr('links.domains.add') }}
            </Button>
        </template>
        <section v-if="view === 'domains'" class="grid gap-5">
            <header class="grid gap-1">
                <h1 class="text-2xl font-semibold">{{ tr('links.domains.title') }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{ tr('links.domains.description') }}
                </p>
            </header>
            <p v-if="cnameTarget" class="rounded-lg border p-4 text-sm">
                {{ tr('links.domains.cnameInstruction', { target: cnameTarget }) }}
            </p>
            <p v-else class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{ tr('links.domains.cnameUnavailable') }}
            </p>
            <output v-if="domainMessage" class="block text-sm text-muted-foreground">
                {{ domainMessage }}
            </output>
            <p v-if="domainError" class="text-sm text-destructive" role="alert">{{ domainError }}</p>
            <ActionEmptyState
                v-if="!domains.length"
                :actions="domainEmptyActions"
                :description="tr('links.domains.emptyDescription')"
                :title="tr('links.domains.emptyTitle')"
                class="rounded-xl border border-dashed"
            />
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="domain in domains" :key="domain.id">
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ domain.name }}</CardTitle>
                            <CardDescription>{{ domainStatusLabel(domain.status) }}</CardDescription>
                        </CardHeader>
                        <CardContent class="grid gap-3 text-sm">
                            <p>
                                CNAME · <code>{{ domain.name }}</code> →
                                <code v-if="cnameTarget">{{ cnameTarget }}</code>
                                <span v-else class="text-muted-foreground">{{
                                    tr('links.domains.publicDomainMissing')
                                }}</span>
                            </p>
                            <div
                                v-if="isOwner && domain.status === 'pending' && domain.verificationToken"
                                class="grid gap-1 rounded-md border p-3"
                            >
                                <span class="font-medium">{{ tr('links.domains.txtOwnershipRecord') }}</span>
                                <code class="break-all">{{ domain.verificationHost }}</code>
                                <code class="break-all">profiletailors-link-domain={{ domain.verificationToken }}</code>
                            </div>
                            <p v-if="domain.status === 'pending' && !isOwner" class="text-muted-foreground">
                                {{ tr('links.domains.askOwner') }}
                            </p>
                        </CardContent>
                        <CardFooter v-if="isOwner" class="flex flex-wrap gap-2">
                            <Button
                                v-if="domain.status === 'pending'"
                                :disabled="domainBusy"
                                size="sm"
                                type="button"
                                @click="verifyDomain(domain)"
                            >
                                {{ tr('links.domains.verifyTxt') }}
                            </Button>
                            <Button
                                :disabled="domainBusy"
                                size="sm"
                                type="button"
                                variant="outline"
                                @click="pendingDelete = { kind: 'domain', domain }"
                            >
                                {{ tr('links.domains.delete') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="domainDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle id="link-domain-title">{{ tr('links.domains.add') }} </DialogTitle>
                        <DialogDescription>{{ tr('links.domains.addDescription') }} </DialogDescription>
                    </DialogHeader>
                    <label class="grid gap-1 text-sm" for="link-domain-name">
                        <span>{{ tr('links.domains.name') }}</span>
                        <input
                            id="link-domain-name"
                            v-model="domainName"
                            autocomplete="url"
                            class="rounded-md border bg-background p-2 text-sm"
                            maxlength="253"
                            required
                            type="text"
                        />
                    </label>
                    <p v-if="domainError" class="text-sm text-destructive" role="alert">{{ domainError }}</p>
                    <Button :disabled="domainBusy || !domainName.trim()" type="button" @click="createDomain">
                        {{ tr('links.domains.generateTxt') }}
                    </Button>
                </DialogContent>
            </Dialog>
        </section>
        <section v-else-if="view === 'collections'" class="grid gap-5">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 class="text-2xl font-semibold">{{ tr('links.collections.title') }}</h1>
                    <p class="text-sm text-muted-foreground">
                        {{ tr('links.collections.description') }}
                    </p>
                </div>
                <Button v-if="isOwner" type="button" @click="collectionDialog = true"
                    >{{ tr('links.collections.new') }}
                </Button>
            </header>
            <p v-if="collectionError" class="text-sm text-destructive" role="alert">
                {{ collectionError }}
            </p>
            <ActionEmptyState
                v-if="!collections.length"
                class="rounded-xl border"
                :title="tr('links.collections.emptyTitle')"
                :description="tr('links.collections.emptyDescription')"
                :actions="collectionEmptyActions"
            />
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="collection in collections" :key="collection.id">
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ collection.name }}</CardTitle>
                            <CardDescription
                                >{{
                                    tr(
                                        'links.collections.linkCount',
                                        { count: collection.linkCount },
                                        collection.linkCount,
                                    )
                                }}
                            </CardDescription>
                        </CardHeader>
                        <CardFooter v-if="isOwner">
                            <Button
                                :disabled="collectionBusy"
                                size="sm"
                                type="button"
                                variant="outline"
                                @click="pendingDelete = { kind: 'collection', collection }"
                            >
                                {{ tr('links.collections.delete') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="collectionDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{{ tr('links.collections.new') }}</DialogTitle>
                        <DialogDescription>{{ tr('links.collections.removeDescription') }} </DialogDescription>
                    </DialogHeader>
                    <label class="grid gap-1 text-sm" for="link-collection-name">
                        <span>{{ tr('links.collections.name') }}</span>
                        <input
                            id="link-collection-name"
                            v-model="collectionName"
                            class="rounded-md border bg-background p-2"
                            maxlength="120"
                            required
                        />
                    </label>
                    <p v-if="collectionError" class="text-sm text-destructive" role="alert">
                        {{ collectionError }}
                    </p>
                    <Button
                        :disabled="collectionBusy || !collectionName.trim()"
                        type="button"
                        @click="createCollection"
                    >
                        {{ tr('links.collections.save') }}
                    </Button>
                </DialogContent>
            </Dialog>
        </section>
        <section v-else-if="view === 'preferences'" class="grid max-w-2xl gap-5">
            <header class="grid gap-1">
                <h1 class="text-2xl font-semibold">
                    {{ tr('links.preferences.title') }}
                </h1>
                <p class="text-sm text-muted-foreground">
                    {{ tr('links.preferences.description') }}
                </p>
            </header>
            <Card>
                <CardHeader>
                    <CardTitle>{{ tr('links.preferences.defaultDomain') }}</CardTitle>
                    <CardDescription>{{ tr('links.preferences.defaultDomainDescription') }} </CardDescription>
                </CardHeader>
                <CardContent class="grid gap-3">
                    <label class="grid gap-1 text-sm" for="links-default-domain">
                        <span>{{ tr('links.preferences.shareDomain') }}</span>
                        <select
                            id="links-default-domain"
                            v-model="defaultDomainChoice"
                            :disabled="!isOwner"
                            class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                        >
                            <option value="">{{ tr('links.preferences.globalOrigin') }}</option>
                            <option
                                v-for="domain in domains.filter((item) => item.status === 'verified')"
                                :key="domain.id"
                                :value="String(domain.id)"
                            >
                                {{ domain.name }}
                            </option>
                        </select>
                    </label>
                    <p class="text-sm text-muted-foreground">
                        {{
                            tr('links.preferences.currentOrigin', {
                                origin: publicUrl ?? tr('links.preferences.notConfigured'),
                            })
                        }}
                    </p>
                    <output v-if="preferenceMessage" class="block text-sm text-muted-foreground">
                        {{ preferenceMessage }}
                    </output>
                    <Button v-if="isOwner" :disabled="preferenceBusy" type="button" @click="savePreferences"
                        >{{ tr('links.preferences.save') }}
                    </Button>
                </CardContent>
            </Card>
        </section>
        <section v-else-if="view === 'analytics'" class="grid gap-5">
            <header class="grid gap-1">
                <h1 class="text-2xl font-semibold">{{ tr('links.analytics.title') }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{ tr('links.analytics.description') }}
                </p>
            </header>
            <ActionEmptyState
                v-if="!analytics.totalLinks"
                class="rounded-xl border"
                :title="tr('links.analytics.emptyTitle')"
                :description="tr('links.analytics.emptyDescription')"
                :actions="analyticsEmptyActions"
            />
            <template v-else>
                <div class="grid min-w-0 gap-4 @lg/main:grid-cols-4">
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ tr('links.analytics.totalClicks') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.totalClicks }}
                            </p></CardContent
                        >
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ tr('links.analytics.activeLinks') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.activeLinks }}
                            </p></CardContent
                        >
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ tr('links.analytics.archivedLinks') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.archivedLinks }}
                            </p></CardContent
                        >
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ tr('links.analytics.totalLinks') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.totalLinks }}
                            </p></CardContent
                        >
                    </Card>
                </div>
                <section aria-labelledby="top-links-title" class="grid gap-3">
                    <h2 id="top-links-title" class="text-lg font-semibold">
                        {{ tr('links.analytics.topLinks') }}
                    </h2>
                    <ol class="grid gap-2">
                        <li
                            v-for="link in topLinks"
                            :key="link.id"
                            class="flex flex-wrap items-center justify-between gap-3 rounded-lg border p-3"
                        >
                            <div class="min-w-0">
                                <p class="font-medium">{{ link.slug }}</p>
                                <p class="truncate text-sm text-muted-foreground">{{ link.destination }}</p>
                            </div>
                            <span class="tabular-nums text-sm"
                                >{{ link.clicks }}
                                {{ tr('links.analytics.clickCount', { count: link.clicks }, link.clicks) }}</span
                            >
                        </li>
                    </ol>
                </section>
            </template>
        </section>
        <template v-else>
            <div>
                <h1 class="text-2xl font-semibold">{{ tr('links.title') }}</h1>
                <p class="mt-1 text-sm text-muted-foreground">
                    {{ tr('links.shortLinks.workspaceDescription', { workspace: activeWorkspace.name }) }}
                </p>
            </div>
            <p v-if="!publicUrl" class="rounded-lg border p-4 text-sm">
                {{ tr('links.shortLinks.publicDomainNotice') }}
            </p>
            <div v-if="links.length" class="divide-y rounded-lg border">
                <div v-for="link in links" :key="link.id" class="flex flex-wrap items-center justify-between gap-3 p-4">
                    <div class="min-w-0 flex-1">
                        <a
                            v-if="publicUrl"
                            :href="address(link)"
                            class="font-medium text-brand-red-text underline"
                            rel="noopener noreferrer"
                            target="_blank"
                            >{{ address(link) }}</a><span v-else class="font-medium">{{ link.slug }}</span>
                        <p class="truncate text-sm text-muted-foreground">{{ link.destination }}</p>
                        <p v-if="link.collection_name" class="text-xs text-muted-foreground">
                            {{ tr('links.shortLinks.collection', { collection: link.collection_name }) }}
                        </p>
                        <p class="text-xs text-muted-foreground">
                            {{ link.clicks }}
                            {{ tr('links.shortLinks.visitCount', { count: link.clicks }, link.clicks) }}
                            · {{ linkStatus(link) }}
                            <template v-if="link.expires_at">
                                ·
                                {{
                                    tr('links.shortLinks.expires', {
                                        date: new Intl.DateTimeFormat(locale, {
                                            dateStyle: 'medium',
                                            timeStyle: 'short',
                                        }).format(new Date(link.expires_at * 1000)),
                                    })
                                }}
                            </template>
                        </p>
                    </div>
                    <Button
                        :aria-label="tr('links.shortLinks.editLabel', { slug: link.slug })"
                        size="sm"
                        variant="outline"
                        @click="edit(link)"
                        >{{ tr('links.shortLinks.edit') }}
                    </Button>
                </div>
            </div>
            <ActionEmptyState
                v-else
                :actions="shortLinksEmptyActions"
                :description="tr('links.shortLinks.emptyDescription')"
                :title="tr('links.shortLinks.emptyTitle')"
                class="rounded-xl border border-dashed"
            />
            <Dialog v-model:open="open">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle
                            >{{ selected ? tr('links.shortLinks.editLink') : tr('links.shortLinks.create') }}
                        </DialogTitle>
                        <DialogDescription>{{ tr('links.shortLinks.dialogDescription') }} </DialogDescription>
                    </DialogHeader>
                    <form class="grid gap-4" @submit.prevent="submit()">
                        <label class="grid gap-1 text-sm"
                            >{{ tr('links.shortLinks.name')
                            }}<input
                                v-model="slug"
                                :disabled="!!selected"
                                class="rounded-md border bg-background p-2"
                                maxlength="128"
                                required
                            /><span class="text-xs text-muted-foreground">{{
                                selected
                                    ? tr('links.shortLinks.nameLocked')
                                    : shortName
                                      ? tr('links.shortLinks.namePreview', { name: shortName })
                                      : tr('links.shortLinks.nameHelp')
                            }}</span></label
                        >
                        <label class="grid gap-1 text-sm"
                            >{{ tr('links.shortLinks.destination')
                            }}<input
                                v-model="destination"
                                class="rounded-md border bg-background p-2"
                                maxlength="2048"
                                required
                                type="url"
                        /></label>
                        <label class="grid gap-1 text-sm" for="link-collection-select">
                            <span>{{ tr('links.shortLinks.collectionLabel') }}</span>
                            <select
                                id="link-collection-select"
                                v-model="collectionId"
                                :aria-label="tr('links.shortLinks.collectionLabel')"
                                class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                            >
                                <option value="">{{ tr('links.shortLinks.noCollection') }}</option>
                                <option
                                    v-for="collection in collections"
                                    :key="collection.id"
                                    :value="String(collection.id)"
                                >
                                    {{ collection.name }}
                                </option>
                            </select>
                        </label>
                        <div class="grid gap-2">
                            <Label for="link-expiry">{{ tr('links.shortLinks.expiration') }}</Label>
                            <DateTimePicker
                                id="link-expiry"
                                v-model="expiry"
                                :label="tr('links.shortLinks.expiration')"
                                default-time="23:59"
                            />
                        </div>
                        <p v-if="error" class="text-sm text-destructive" role="alert">{{ error }}</p>
                        <div class="flex gap-2">
                            <Button :disabled="busy" type="submit">{{ tr('links.shortLinks.save') }} </Button>
                            <Button
                                v-if="selected"
                                :disabled="busy"
                                type="button"
                                variant="outline"
                                @click="submit(selected.archived ? 'restore' : 'archive')"
                                >{{
                                    selected.archived ? tr('links.shortLinks.restore') : tr('links.shortLinks.archive')
                                }}
                            </Button>
                        </div>
                    </form>
                </DialogContent>
            </Dialog>
        </template>
        <ConfirmActionDialog
            :busy="domainBusy || collectionBusy"
            :confirm-label="confirmDialog?.confirmLabel"
            :description="confirmDialog?.description"
            :open="Boolean(pendingDelete)"
            :title="confirmDialog?.title ?? ''"
            confirm-variant="destructive"
            @cancel="pendingDelete = null"
            @confirm="confirmDelete"
            @update:open="(value) => !value && (pendingDelete = null)"
        />
    </WorkspaceShell>
</template>
