<script setup lang="ts">
import { computed, ref } from 'vue';
import { router } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { post, RequestError } from '@/lib/workspace-requests';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';
import { language, t } from '@/lib/locale';

type ShortLink = {
    id: number;
    slug: string;
    destination: string;
    archived: boolean;
    expires_at: number | null;
    clicks: number;
    revision: number;
};
const props = defineProps<{
    activeWorkspace: { id: number; name: string };
    links: ShortLink[];
    csrfToken: string;
    publicUrl: string | null;
}>();
const open = ref(false),
    busy = ref(false),
    error = ref(''),
    slug = ref(''),
    destination = ref(''),
    expiry = ref('');
const selected = ref<ShortLink>();
const shortName = computed(() =>
    slug.value
        .normalize('NFKD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .trim()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, ''),
);
const path = '/w/' + props.activeWorkspace.id + '/links';
function edit(link?: ShortLink) {
    selected.value = link;
    slug.value = link?.slug ?? '';
    destination.value = link?.destination ?? '';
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
        const data: Record<string, string | number> = { action };
        if (selected.value) data.revision = selected.value.revision;
        if (action === 'save') {
            data.destination = destination.value;
            if (!selected.value) data.slug = shortName.value;
            if (expiry.value) data.expires_at = Math.floor(new Date(expiry.value + 'Z').getTime() / 1000);
        }
        await post(path + (selected.value ? '/' + selected.value.id : ''), data, props.csrfToken);
        open.value = false;
        router.reload({ only: ['links'] });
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
</script>
<template>
    <WorkspaceShell :title="t('Links', 'Enlaces')">
        <template #toolbar><Button size="sm" @click="edit()">{{ t('Create link', 'Crear enlace') }}</Button></template>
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
                    'Set LINKS_PUBLIC_URL to show shareable links.',
                    'Configura LINKS_PUBLIC_URL para mostrar enlaces compartibles.',
                )
            }}
        </p>
        <div v-if="links.length" class="divide-y rounded-lg border">
            <div v-for="link in links" :key="link.id" class="flex flex-wrap items-center justify-between gap-3 p-4">
                <div class="min-w-0 flex-1">
                    <a
                        v-if="publicUrl"
                        :href="address(link)"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="font-medium text-primary underline"
                        >{{ address(link) }}</a
                    ><span v-else class="font-medium">{{ link.slug }}</span>
                    <p class="truncate text-sm text-muted-foreground">{{ link.destination }}</p>
                    <p class="text-xs text-muted-foreground">
                        {{ link.clicks }}
                        {{ t(link.clicks === 1 ? 'visit' : 'visits', link.clicks === 1 ? 'visita' : 'visitas') }} ·
                        {{ linkStatus(link)
                        }}<template v-if="link.expires_at">
                            · {{ t('Expires ', 'Vence ')
                            }}{{ new Date(link.expires_at * 1000).toLocaleString(language) }}</template
                        >
                    </p>
                </div>
                <Button
                    variant="outline"
                    size="sm"
                    :aria-label="t('Edit ', 'Editar ') + link.slug"
                    @click="edit(link)"
                    >{{ t('Edit', 'Editar') }}</Button
                >
            </div>
        </div>
        <p v-else class="rounded-lg border border-dashed p-8 text-center text-sm text-muted-foreground">
            {{
                t(
                    'No links yet. Create one to share a destination.',
                    'Todavía no hay enlaces. Crea uno para compartir un destino.',
                )
            }}
        </p>
        <Dialog v-model:open="open"
            ><DialogContent>
                <DialogHeader
                    ><DialogTitle>{{
                        selected ? t('Edit link', 'Editar enlace') : t('Create link', 'Crear enlace')
                    }}</DialogTitle
                    ><DialogDescription>{{
                        t(
                            'Short links redirect to the destination until archived or expired.',
                            'Los enlaces cortos redirigen al destino hasta que se archivan o vencen.',
                        )
                    }}</DialogDescription></DialogHeader
                >
                <form class="grid gap-4" @submit.prevent="submit()">
                    <label class="grid gap-1 text-sm"
                        >{{ t('Short name', 'Nombre corto')
                        }}<input
                            v-model="slug"
                            :disabled="!!selected"
                            required
                            maxlength="128"
                            class="rounded-md border bg-background p-2"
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
                            type="url"
                            required
                            maxlength="2048"
                            class="rounded-md border bg-background p-2"
                    /></label>
                    <label class="grid gap-1 text-sm"
                        >{{ t('Expiration in UTC, optional', 'Vencimiento en UTC, opcional')
                        }}<input v-model="expiry" type="datetime-local" class="rounded-md border bg-background p-2"
                    /></label>
                    <p v-if="error" role="alert" class="text-sm text-destructive">{{ error }}</p>
                    <div class="flex gap-2">
                        <Button type="submit" :disabled="busy">{{ t('Save', 'Guardar') }}</Button
                        ><Button
                            v-if="selected"
                            type="button"
                            variant="outline"
                            :disabled="busy"
                            @click="submit(selected.archived ? 'restore' : 'archive')"
                            >{{ selected.archived ? t('Restore', 'Restaurar') : t('Archive', 'Archivar') }}</Button
                        >
                    </div>
                </form>
            </DialogContent></Dialog
        >
    </WorkspaceShell>
</template>
