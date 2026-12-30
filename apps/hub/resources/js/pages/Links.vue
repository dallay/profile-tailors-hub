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
import { language, t } from '@/lib/locale';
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
const { t: tr } = useI18n();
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
                  label: t('Add custom domain', 'Añadir dominio personalizado'),
                  onClick: () => (domainDialog.value = true),
              },
          ]
        : [],
);
const collectionEmptyActions = computed<EmptyStateAction[]>(() =>
    isOwner.value
        ? [{ label: t('Create a collection', 'Crear una colección'), onClick: () => (collectionDialog.value = true) }]
        : [],
);
const analyticsEmptyActions = computed<EmptyStateAction[]>(() => [
    { label: t('Create a short link', 'Crear un enlace corto'), href: `${path}?view=short-links` },
]);
const shortLinksEmptyActions = computed<EmptyStateAction[]>(() => [
    { label: t('Create your first link', 'Crear primer enlace'), onClick: () => edit() },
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
        error.value = t(
            'Enter a short name that produces 3 to 64 letters, numbers or hyphens.',
            'Escribe un nombre corto de 3 a 64 letras, números o guiones.',
        );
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
            error.value = selected.value
                ? t(
                      'This link changed. Close the dialog and refresh before trying again.',
                      'Este enlace cambió. Cierra el diálogo y actualiza antes de volver a intentarlo.',
                  )
                : t(
                      'This short name is already in use. Choose another.',
                      'Ese nombre corto ya está en uso. Elige otro.',
                  );
        } else if (reason instanceof RequestError && reason.status === 422) {
            error.value = t(
                'Check that the destination is an HTTP or HTTPS URL and the expiration is in the future.',
                'Comprueba que el destino use HTTP o HTTPS y que el vencimiento sea futuro.',
            );
        } else {
            error.value = t(
                'Could not save this link. Please try again.',
                'No se pudo guardar el enlace. Vuelve a intentarlo.',
            );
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
        ? t('Archived', 'Archivado')
        : link.expires_at && link.expires_at * 1000 <= Date.now()
          ? t('Expired', 'Vencido')
          : t('Active', 'Activo');
}

function domainStatusLabel(status: string) {
    if (status === 'verified') return t('Verified', 'Verificado');
    if (status === 'pending') return t('Pending verification', 'Verificación pendiente');
    return t('Needs attention: ', 'Requiere atención: ') + status.replaceAll('_', ' ');
}

async function createDomain() {
    if (domainBusy.value || !isOwner.value) return;
    domainError.value = '';
    domainBusy.value = true;
    try {
        await post(path + '/domains', { name: domainName.value }, props.csrfToken);
        domainDialog.value = false;
        domainName.value = '';
        domainMessage.value = t('DNS ownership record created.', 'Registro DNS de propiedad creado.');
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
        domainMessage.value = result.verified
            ? t('Domain verified.', 'Dominio verificado.')
            : t('The TXT record was not found yet.', 'Todavía no se encuentra el registro TXT.');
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
        domainMessage.value = t('Domain removed.', 'Dominio eliminado.');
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
        preferenceMessage.value = t('Preferences saved.', 'Preferencias guardadas.');
        await router.reload({ only: ['defaultDomainId', 'publicUrl'] });
    } catch (reason) {
        preferenceMessage.value = message(reason);
    } finally {
        preferenceBusy.value = false;
    }
}
</script>
<template>
    <WorkspaceShell :title="t('Links', 'Enlaces')">
        <template #toolbar>
            <Button v-if="view === 'short-links'" size="sm" @click="edit()"
                >{{ t('Create link', 'Crear enlace') }}
            </Button>
            <Button v-else-if="view === 'domains' && isOwner" size="sm" @click="domainDialog = true"
                >{{ t('Add domain', 'Añadir dominio') }}
            </Button>
        </template>
        <section v-if="view === 'domains'" class="grid gap-5">
            <header class="grid gap-1">
                <h1 class="text-2xl font-semibold">{{ t('Custom domains', 'Dominios personalizados') }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Verified domains work for every active link in this workspace.',
                            'Los dominios verificados funcionan para todos los enlaces activos de este espacio.',
                        )
                    }}
                </p>
            </header>
            <p v-if="cnameTarget" class="rounded-lg border p-4 text-sm">
                {{ t('Point each custom domain to ', 'Apunta cada dominio a ') }}<code>{{ cnameTarget }}</code
                >{{ t(' with a CNAME record.', ' con un registro CNAME.') }}
            </p>
            <p v-else class="rounded-lg border p-4 text-sm text-muted-foreground">
                {{
                    t(
                        'A public link domain must be configured before the CNAME target can be shown.',
                        'Se debe configurar un dominio público de enlaces antes de poder mostrar el destino CNAME.',
                    )
                }}
            </p>
            <output v-if="domainMessage" class="block text-sm text-muted-foreground">
                {{ domainMessage }}
            </output>
            <p v-if="domainError" class="text-sm text-destructive" role="alert">{{ domainError }}</p>
            <ActionEmptyState
                v-if="!domains.length"
                :actions="domainEmptyActions"
                :description="
                    t(
                        'Add a domain to get a DNS TXT record to verify ownership.',
                        'Añade un dominio para recibir un registro DNS TXT y verificar su propiedad.',
                    )
                "
                :title="t('No custom domains yet', 'Todavía no hay dominios personalizados')"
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
                                    t('Public link domain not configured', 'Dominio público de enlaces sin configurar')
                                }}</span>
                            </p>
                            <div
                                v-if="isOwner && domain.status === 'pending' && domain.verificationToken"
                                class="grid gap-1 rounded-md border p-3"
                            >
                                <span class="font-medium">{{
                                    t('TXT ownership record', 'Registro TXT de propiedad')
                                }}</span>
                                <code class="break-all">{{ domain.verificationHost }}</code>
                                <code class="break-all">profiletailors-link-domain={{ domain.verificationToken }}</code>
                            </div>
                            <p v-if="domain.status === 'pending' && !isOwner" class="text-muted-foreground">
                                {{
                                    t(
                                        'Ask a workspace Owner to add the TXT record.',
                                        'Pide a un propietario que añada el registro TXT.',
                                    )
                                }}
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
                                {{ t('Verify TXT record', 'Verificar TXT') }}
                            </Button>
                            <Button
                                :disabled="domainBusy"
                                size="sm"
                                type="button"
                                variant="outline"
                                @click="pendingDelete = { kind: 'domain', domain }"
                            >
                                {{ t('Delete domain', 'Eliminar dominio') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="domainDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle id="link-domain-title"
                            >{{ t('Add custom domain', 'Añadir dominio personalizado') }}
                        </DialogTitle>
                        <DialogDescription
                            >{{
                                t(
                                    'Use a hostname that you control, for example go.example.com.',
                                    'Usa un nombre de host que controles, por ejemplo go.example.com.',
                                )
                            }}
                        </DialogDescription>
                    </DialogHeader>
                    <label class="grid gap-1 text-sm" for="link-domain-name">
                        <span>{{ t('Domain name', 'Nombre del dominio') }}</span>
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
                        {{ t('Generate TXT record', 'Generar registro TXT') }}
                    </Button>
                </DialogContent>
            </Dialog>
        </section>
        <section v-else-if="view === 'collections'" class="grid gap-5">
            <header class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 class="text-2xl font-semibold">{{ t('Collections', 'Colecciones') }}</h1>
                    <p class="text-sm text-muted-foreground">
                        {{ t('Group short links for this workspace.', 'Agrupa enlaces cortos de este espacio.') }}
                    </p>
                </div>
                <Button v-if="isOwner" type="button" @click="collectionDialog = true"
                    >{{ t('New collection', 'Nueva colección') }}
                </Button>
            </header>
            <p v-if="collectionError" class="text-sm text-destructive" role="alert">
                {{ collectionError }}
            </p>
            <ActionEmptyState
                v-if="!collections.length"
                class="rounded-xl border"
                :title="t('No collections yet', 'Todavía no hay colecciones')"
                :description="
                    t(
                        'Create a collection to group short links in this workspace.',
                        'Crea una colección para agrupar enlaces cortos en este espacio.',
                    )
                "
                :actions="collectionEmptyActions"
            />
            <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
                <article v-for="collection in collections" :key="collection.id">
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ collection.name }}</CardTitle>
                            <CardDescription
                                >{{ collection.linkCount }}
                                {{
                                    t(
                                        collection.linkCount === 1 ? 'link' : 'links',
                                        collection.linkCount === 1 ? 'enlace' : 'enlaces',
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
                                {{ t('Delete collection', 'Eliminar colección') }}
                            </Button>
                        </CardFooter>
                    </Card>
                </article>
            </div>
            <Dialog v-model:open="collectionDialog">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{{ t('New collection', 'Nueva colección') }}</DialogTitle>
                        <DialogDescription
                            >{{
                                t(
                                    'Links stay active when a collection is removed.',
                                    'Los enlaces siguen activos al eliminar una colección.',
                                )
                            }}
                        </DialogDescription>
                    </DialogHeader>
                    <label class="grid gap-1 text-sm" for="link-collection-name">
                        <span>{{ t('Collection name', 'Nombre de la colección') }}</span>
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
                        {{ t('Save collection', 'Guardar colección') }}
                    </Button>
                </DialogContent>
            </Dialog>
        </section>
        <section v-else-if="view === 'preferences'" class="grid max-w-2xl gap-5">
            <header class="grid gap-1">
                <h1 class="text-2xl font-semibold">
                    {{ t('Link preferences', 'Preferencias de enlaces') }}
                </h1>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Choose the default verified domain used to display share URLs.',
                            'Elige el dominio verificado predeterminado para mostrar URLs compartibles.',
                        )
                    }}
                </p>
            </header>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Default domain', 'Dominio predeterminado') }}</CardTitle>
                    <CardDescription
                        >{{
                            t(
                                'The selection applies to every link in this workspace.',
                                'La selección se aplica a todos los enlaces de este espacio.',
                            )
                        }}
                    </CardDescription>
                </CardHeader>
                <CardContent class="grid gap-3">
                    <label class="grid gap-1 text-sm" for="links-default-domain">
                        <span>{{ t('Share URL domain', 'Dominio de la URL compartible') }}</span>
                        <select
                            id="links-default-domain"
                            v-model="defaultDomainChoice"
                            :disabled="!isOwner"
                            class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                        >
                            <option value="">{{ t('Use global origin', 'Usar origen global') }}</option>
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
                        {{ t('Current URL origin: ', 'Origen actual: ')
                        }}{{ publicUrl ?? t('not configured', 'sin configurar') }}
                    </p>
                    <output v-if="preferenceMessage" class="block text-sm text-muted-foreground">
                        {{ preferenceMessage }}
                    </output>
                    <Button v-if="isOwner" :disabled="preferenceBusy" type="button" @click="savePreferences"
                        >{{ t('Save preferences', 'Guardar preferencias') }}
                    </Button>
                </CardContent>
            </Card>
        </section>
        <section v-else-if="view === 'analytics'" class="grid gap-5">
            <header class="grid gap-1">
                <h1 class="text-2xl font-semibold">{{ t('Link analytics', 'Analítica de enlaces') }}</h1>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Click totals come from recorded redirects. No visitor or time-series data is inferred.',
                            'Los clics provienen de redirecciones registradas. No se infieren visitantes ni series temporales.',
                        )
                    }}
                </p>
            </header>
            <ActionEmptyState
                v-if="!analytics.totalLinks"
                class="rounded-xl border"
                :title="t('No link analytics yet', 'Todavía no hay analítica de enlaces')"
                :description="
                    t(
                        'Create a short link to start recording redirect clicks.',
                        'Crea un enlace corto para empezar a registrar clics de redirección.',
                    )
                "
                :actions="analyticsEmptyActions"
            />
            <template v-else>
                <div class="grid min-w-0 gap-4 @lg/main:grid-cols-4">
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ t('Total clicks', 'Clics totales') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.totalClicks }}
                            </p></CardContent
                        >
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ t('Active links', 'Enlaces activos') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.activeLinks }}
                            </p></CardContent
                        >
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ t('Archived links', 'Enlaces archivados') }}</CardTitle>
                        </CardHeader>
                        <CardContent
                            ><p class="text-3xl font-semibold tabular-nums">
                                {{ analytics.archivedLinks }}
                            </p></CardContent
                        >
                    </Card>
                    <Card>
                        <CardHeader>
                            <CardTitle>{{ t('Total links', 'Enlaces totales') }}</CardTitle>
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
                        {{ t('Top links by clicks', 'Enlaces con más clics') }}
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
                                {{
                                    t(link.clicks === 1 ? 'click' : 'clicks', link.clicks === 1 ? 'clic' : 'clics')
                                }}</span
                            >
                        </li>
                    </ol>
                </section>
            </template>
        </section>
        <template v-else>
            <div>
                <h1 class="text-2xl font-semibold">{{ t('Links', 'Enlaces') }}</h1>
                <p class="mt-1 text-sm text-muted-foreground">
                    {{
                        t('Create and manage short links for ', 'Crea y administra enlaces cortos para ') +
                        activeWorkspace.name +
                        '.'
                    }}
                </p>
            </div>
            <p v-if="!publicUrl" class="rounded-lg border p-4 text-sm">
                {{
                    t(
                        'Shareable links will appear once a public link domain is configured.',
                        'Los enlaces compartibles aparecerán cuando se configure un dominio público de enlaces.',
                    )
                }}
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
                            >{{ address(link) }}</a
                        ><span v-else class="font-medium">{{ link.slug }}</span>
                        <p class="truncate text-sm text-muted-foreground">{{ link.destination }}</p>
                        <p v-if="link.collection_name" class="text-xs text-muted-foreground">
                            {{ t('Collection: ', 'Colección: ') }}{{ link.collection_name }}
                        </p>
                        <p class="text-xs text-muted-foreground">
                            {{ link.clicks }}
                            {{ t(link.clicks === 1 ? 'visit' : 'visits', link.clicks === 1 ? 'visita' : 'visitas') }}
                            · {{ linkStatus(link) }}
                            <template v-if="link.expires_at">
                                · {{ t('Expires ', 'Vence ')
                                }}{{ new Date(link.expires_at * 1000).toLocaleString(language) }}
                            </template>
                        </p>
                    </div>
                    <Button
                        :aria-label="t('Edit ', 'Editar ') + link.slug"
                        size="sm"
                        variant="outline"
                        @click="edit(link)"
                        >{{ t('Edit', 'Editar') }}
                    </Button>
                </div>
            </div>
            <ActionEmptyState
                v-else
                :actions="shortLinksEmptyActions"
                :description="t('Create one to share a destination.', 'Crea uno para compartir un destino.')"
                :title="t('No links yet', 'Todavía no hay enlaces')"
                class="rounded-xl border border-dashed"
            />
            <Dialog v-model:open="open">
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle
                            >{{ selected ? t('Edit link', 'Editar enlace') : t('Create link', 'Crear enlace') }}
                        </DialogTitle>
                        <DialogDescription
                            >{{
                                t(
                                    'Short links redirect to the destination until archived or expired.',
                                    'Los enlaces cortos redirigen al destino hasta que se archivan o vencen.',
                                )
                            }}
                        </DialogDescription>
                    </DialogHeader>
                    <form class="grid gap-4" @submit.prevent="submit()">
                        <label class="grid gap-1 text-sm"
                            >{{ t('Short name', 'Nombre corto')
                            }}<input
                                v-model="slug"
                                :disabled="!!selected"
                                class="rounded-md border bg-background p-2"
                                maxlength="128"
                                required
                            /><span class="text-xs text-muted-foreground">{{
                                selected
                                    ? t('The short name cannot be changed.', 'El nombre corto no se puede cambiar.')
                                    : shortName
                                      ? t('Short link name: ', 'Nombre del enlace corto: ') + shortName
                                      : t(
                                            'Letters and numbers will form the short link name.',
                                            'Las letras y los números formarán el nombre corto.',
                                        )
                            }}</span></label
                        >
                        <label class="grid gap-1 text-sm"
                            >{{ t('Destination URL', 'URL de destino')
                            }}<input
                                v-model="destination"
                                class="rounded-md border bg-background p-2"
                                maxlength="2048"
                                required
                                type="url"
                        /></label>
                        <label class="grid gap-1 text-sm" for="link-collection-select">
                            <span>{{ t('Collection', 'Colección') }}</span>
                            <select
                                id="link-collection-select"
                                v-model="collectionId"
                                :aria-label="t('Collection', 'Colección')"
                                class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                            >
                                <option value="">{{ t('No collection', 'Sin colección') }}</option>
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
                            <Label for="link-expiry">{{
                                t('Expiration in UTC, optional', 'Vencimiento en UTC, opcional')
                            }}</Label>
                            <DateTimePicker
                                id="link-expiry"
                                v-model="expiry"
                                :label="t('Expiration in UTC, optional', 'Vencimiento en UTC, opcional')"
                                default-time="23:59"
                            />
                        </div>
                        <p v-if="error" class="text-sm text-destructive" role="alert">{{ error }}</p>
                        <div class="flex gap-2">
                            <Button :disabled="busy" type="submit">{{ t('Save', 'Guardar') }} </Button>
                            <Button
                                v-if="selected"
                                :disabled="busy"
                                type="button"
                                variant="outline"
                                @click="submit(selected.archived ? 'restore' : 'archive')"
                                >{{ selected.archived ? t('Restore', 'Restaurar') : t('Archive', 'Archivar') }}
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
