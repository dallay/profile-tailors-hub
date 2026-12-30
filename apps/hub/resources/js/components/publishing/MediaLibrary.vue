<script lang="ts" setup>
import { computed, onMounted, onUnmounted, ref, useId, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Copy, ImagePlus, Trash2 } from '@lucide/vue';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { post } from '@/lib/workspace-requests';
import { cn } from '@/lib/utils';
import MediaMergeDialog from './MediaMergeDialog.vue';

type MediaFile = {
    id: string;
    name: string;
    size: number;
    attached: boolean;
    visibility: 'private' | 'workspace';
    author: string;
    mine: boolean;
    can_delete: boolean;
    provider: string | null;
    credit_name: string | null;
    credit_url: string | null;
    /** The author's files with these exact bytes; more than one can be merged. */
    copies: number;
};
type MediaPage = { files: MediaFile[]; next_cursor: string | null; selected: MediaFile | null };
const props = defineProps<{
    path: string;
    refresh: number;
    csrf: string;
    invalidate: (path: string) => void;
    picker?: boolean;
    selected?: string;
}>();
const emit = defineEmits<{ choose: [id: string | undefined] }>();
const { t: tr } = useI18n();
const busy = ref(false),
    message = ref(''),
    notice = ref('');
const pendingDelete = ref<MediaFile | null>(null);
const input = ref<HTMLInputElement>();
const uploadInputId = useId();
const emptyPage = (): MediaPage => ({ files: [], next_cursor: null, selected: null });
const page = ref<MediaPage>(emptyPage());
const cursors = ref<(string | null)[]>([null]);
const retryCursors = ref<(string | null)[]>([null]);
const loading = ref(false);
const loaded = ref(false);
const listError = ref('');
let request: AbortController | undefined;
let mounted = false;

// The chosen file may be older than every item on the current page. Keep it visible without
// changing the page cursor or loading all the intervening files.
const pinned = computed(() => {
    const selected = page.value.selected;
    return props.picker &&
        selected &&
        selected.id === props.selected &&
        !page.value.files.some((file) => file.id === selected.id)
        ? selected
        : null;
});
const files = computed(() => (pinned.value ? [pinned.value, ...page.value.files] : page.value.files));
/** Files the reader may merge: their own, with identical copies. */
const repeated = computed(() => files.value.filter((file) => file.mine && file.copies > 1));
const merging = ref<string | null>(null);
const mergeOpen = computed({
    get: () => merging.value !== null,
    set: (value: boolean) => {
        if (!value) merging.value = null;
    },
});

function merged(removed: number) {
    notice.value = removed
        ? t(`Merged ${removed} duplicate image(s).`, `Se fusionaron ${removed} imagen(es) repetida(s).`)
        : '';
    props.invalidate(props.path);
}

async function load(stack: (string | null)[], reset = false) {
    request?.abort();
    const controller = new AbortController();
    const path = props.path;
    request = controller;
    retryCursors.value = stack;
    if (reset) {
        // Do not display another workspace's data while its replacement request is pending.
        page.value = emptyPage();
        cursors.value = [null];
        loaded.value = false;
    }
    loading.value = true;
    listError.value = '';
    try {
        const query = new URLSearchParams();
        const after = stack.at(-1);
        if (after) query.set('after', after);
        if (props.picker && props.selected) query.set('selected', props.selected);
        const url = query.size ? `${path}?${query}` : path;
        const response = await fetch(url, {
            headers: { Accept: 'application/json' },
            signal: controller.signal,
        });
        if (request !== controller || !mounted || props.path !== path) return;
        if (!response.ok) {
            // Revocation or archival after a successful page must not leave the old metadata
            // on screen once the server has denied the next collection read.
            if (response.status === 403 || response.status === 404) {
                page.value = emptyPage();
                cursors.value = [null];
                retryCursors.value = [null];
                loaded.value = false;
            }
            throw new Error(`Image library request failed with ${response.status}`);
        }
        const data = (await response.json()) as MediaPage;
        if (request !== controller || !mounted || props.path !== path) return;
        page.value = data;
        cursors.value = stack;
        loaded.value = true;
    } catch {
        if (request === controller && mounted && props.path === path && !controller.signal.aborted) {
            listError.value = t(
                'Could not load images. Try again.',
                'No se pudieron cargar las imágenes. Inténtalo de nuevo.',
            );
        }
    } finally {
        if (request === controller) loading.value = false;
    }
}

function nextPage() {
    if (page.value.next_cursor && !loading.value) void load([...cursors.value, page.value.next_cursor]);
}

function previousPage() {
    if (cursors.value.length > 1 && !loading.value) void load(cursors.value.slice(0, -1));
}

onMounted(() => {
    mounted = true;
    void load([null], true);
});
watch(
    () => [props.path, props.refresh, props.selected] as const,
    ([path, refresh], [previousPath, previousRefresh]) => {
        if (!mounted) return;
        const reset = path !== previousPath || refresh !== previousRefresh;
        if (path !== previousPath) message.value = '';
        void load(reset ? [null] : cursors.value, reset);
    },
);
onUnmounted(() => {
    mounted = false;
    request?.abort();
});

async function upload() {
    const file = input.value?.files?.[0];
    if (!file || busy.value) return;
    input.value!.value = '';
    busy.value = true;
    message.value = '';
    notice.value = '';
    const path = props.path;
    const invalidate = props.invalidate;
    try {
        if (file.size > 5 * 1024 * 1024) throw new Error('Image is larger than 5 MiB');
        const data = new FormData();
        data.append('image', file);
        const response = await fetch(path, {
            method: 'POST',
            headers: { Accept: 'application/json', 'X-CSRF-TOKEN': props.csrf },
            body: data,
        });
        if (!response.ok) throw new Error(`Image upload failed with ${response.status}`);
        const { id, duplicate } = (await response.json()) as { id: string; duplicate?: boolean };
        if (mounted && props.path === path && duplicate) {
            notice.value = t(
                'You already had this image, so the existing one is used.',
                'Ya tenías esta imagen, así que se usa la existente.',
            );
        }
        if (mounted && props.path === path && props.picker) emit('choose', id);
        invalidate(path);
    } catch {
        if (!mounted || props.path !== path) return;
        message.value = t(
            'Upload failed. Choose a valid JPEG or PNG up to 5 MiB and 4096 px per side.',
            'No se pudo subir. Usa JPEG o PNG de hasta 5 MiB y 4096 px por lado.',
        );
    } finally {
        busy.value = false;
    }
}

function requestRemove(file: MediaFile) {
    if (busy.value) return;
    pendingDelete.value = file;
}

async function confirmRemove() {
    const file = pendingDelete.value;
    if (!file || busy.value) return;
    busy.value = true;
    message.value = '';
    const path = props.path;
    const invalidate = props.invalidate;
    try {
        await post(path + '/' + file.id + '/delete', {}, props.csrf);
        invalidate(path);
    } catch {
        if (!mounted || props.path !== path) return;
        message.value = t(
            'Cannot remove this file. Check whether it is in use.',
            'No se puede eliminar. Comprueba si está en uso.',
        );
    } finally {
        busy.value = false;
        pendingDelete.value = null;
    }
}
</script>
<template>
    <section class="flex min-w-0 flex-col gap-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
            <component :is="picker ? 'h3' : 'h2'" class="font-semibold">
                {{ t('Image library', 'Biblioteca de imágenes') }}
            </component>
            <label :for="uploadInputId" class="sr-only">
                {{ t('Image file to upload', 'Archivo de imagen para subir') }}
            </label>
            <input
                :id="uploadInputId"
                ref="input"
                accept="image/jpeg,image/png"
                class="sr-only peer"
                name="image"
                type="file"
                @change="upload"
            />
            <Button
                :disabled="busy"
                class="peer-focus-visible:ring-2 peer-focus-visible:ring-ring peer-focus-visible:ring-offset-2"
                size="sm"
                type="button"
                variant="outline"
                @click="input?.click()"
            >
                <ImagePlus data-icon="inline-start" />
                {{ t('Upload image', 'Subir imagen') }}
            </Button>
        </div>
        <p v-if="message" class="text-sm text-destructive" role="alert">{{ message }}</p>
        <output v-if="notice" class="block text-sm text-muted-foreground">{{ notice }}</output>
        <Alert v-if="!picker && repeated.length" role="note">
            <Copy />
            <AlertTitle>{{ t('You have identical images', 'Tienes imágenes repetidas') }}</AlertTitle>
            <AlertDescription>
                {{
                    t(
                        'Some images in your library are exact copies. Review them to keep one; posts keep looking the same.',
                        'Algunas imágenes de tu biblioteca son copias exactas. Revísalas para quedarte con una; las publicaciones se seguirán viendo igual.',
                    )
                }}
            </AlertDescription>
        </Alert>
        <div v-if="listError" class="flex flex-wrap items-center gap-2 text-sm text-destructive" role="alert">
            {{ listError }}
            <Button :disabled="loading" size="sm" variant="outline" @click="load(retryCursors)"
                >{{ t('Retry', 'Reintentar') }}
            </Button>
        </div>
        <nav
            v-if="loaded && (cursors.length > 1 || page.next_cursor)"
            :aria-label="t('Image library pagination', 'Paginación de imágenes')"
            class="flex flex-wrap items-center justify-between gap-2"
        >
            <Button
                :disabled="busy || loading || cursors.length === 1"
                size="sm"
                variant="outline"
                @click="previousPage"
                >{{ t('Previous page', 'Página anterior') }}
            </Button>
            <span aria-live="polite" class="text-sm text-muted-foreground"
                >{{ t('Page', 'Página') }} {{ cursors.length }}</span
            >
            <Button :disabled="busy || loading || !page.next_cursor" size="sm" variant="outline" @click="nextPage"
                >{{ t('Next page', 'Página siguiente') }}
            </Button>
        </nav>
        <output v-if="loading && !loaded" class="block text-sm text-muted-foreground">
            {{ t('Loading images…', 'Cargando imágenes…') }}
        </output>
        <p
            v-if="picker && selected && loaded && !loading && !listError && !page.selected"
            class="text-sm text-destructive"
            role="alert"
        >
            {{ t('The selected image is no longer available.', 'La imagen seleccionada ya no está disponible.') }}
        </p>
        <Empty v-if="loaded && !files.length && !listError">
            <EmptyHeader>
                <EmptyTitle
                    >{{
                        cursors.length === 1
                            ? t('No images yet', 'Todavía no hay imágenes')
                            : t('No images on this page', 'No hay imágenes en esta página')
                    }}
                </EmptyTitle>
                <EmptyDescription>
                    {{ t('Images shared with this workspace', 'Imágenes compartidas en este espacio') }}
                    · JPEG / PNG · 5 MiB
                </EmptyDescription>
            </EmptyHeader>
        </Empty>
        <div
            v-if="files.length"
            :class="
                cn(
                    picker && 'max-h-52 auto-rows-max content-start overflow-y-auto sm:grid-cols-3',
                    !picker && 'sm:grid-cols-3 lg:grid-cols-5',
                )
            "
            class="grid grid-cols-2 gap-3"
        >
            <article
                v-for="file in files"
                :key="file.id"
                :class="cn(selected === file.id && 'border-primary')"
                class="min-w-0 overflow-hidden rounded-lg border"
            >
                <button
                    type="button"
                    class="block w-full text-left hover:bg-muted"
                    :aria-pressed="selected === file.id"
                    @click="emit('choose', selected === file.id ? undefined : file.id)"
                >
                    <img
                        :src="path + '/' + file.id"
                        alt=""
                        class="aspect-video w-full bg-muted object-contain"
                        loading="lazy"
                    />
                    <span class="block truncate px-2 pt-1 text-sm">{{ file.name }}</span>
                </button>
                <p
                    v-if="file.credit_name && file.credit_url"
                    class="truncate px-2 pt-0.5 text-xs text-muted-foreground"
                >
                    {{ t('Photo by', 'Foto de') }}
                    <a
                        :href="file.credit_url"
                        class="underline hover:text-foreground"
                        rel="noopener noreferrer"
                        target="_blank"
                        >{{ file.credit_name }}</a
                    >
                    {{ t('on', 'en') }}
                    <a
                        class="underline hover:text-foreground"
                        href="https://unsplash.com/?utm_source=profile_tailors&utm_medium=referral"
                        rel="noopener noreferrer"
                        target="_blank"
                        >Unsplash</a
                    >
                </p>
                <p v-if="pinned?.id === file.id" class="px-2 pt-1 text-xs font-medium text-muted-foreground">
                    {{ t('Selected from another page', 'Seleccionada de otra página') }}
                </p>
                <p class="truncate px-2 pb-1 text-xs text-muted-foreground">
                    {{
                        file.visibility === 'private'
                            ? t('Private', 'Privada')
                            : file.mine
                              ? t('Shared', 'Compartida')
                              : t(`By ${file.author}`, `De ${file.author}`)
                    }}
                </p>
                <div
                    v-if="!picker"
                    class="flex items-center justify-between gap-1 px-2 pb-1 text-xs text-muted-foreground"
                >
                    {{ Math.ceil(file.size / 1024) }} KiB
                    <Button
                        v-if="file.mine && file.copies > 1"
                        :aria-label="
                            t(
                                `Review ${file.copies} identical copies of ${file.name}`,
                                `Revisar ${file.copies} copias iguales de ${file.name}`,
                            )
                        "
                        size="xs"
                        variant="outline"
                        @click="merging = file.id"
                    >
                        <Copy data-icon="inline-start" />
                        {{ t(`${file.copies} copies`, `${file.copies} copias`) }}
                    </Button>
                    <span v-if="file.attached">{{ t('In use', 'En uso') }}</span>
                    <Button
                        v-else-if="file.can_delete"
                        :aria-label="t('Remove ', 'Eliminar ') + file.name"
                        :disabled="busy"
                        size="icon"
                        variant="ghost"
                        @click="requestRemove(file)"
                    >
                        <Trash2 />
                    </Button>
                </div>
            </article>
        </div>
        <MediaMergeDialog
            v-if="!picker"
            v-model:open="mergeOpen"
            :csrf="csrf"
            :file="merging"
            :path="path"
            @merged="merged"
        />
        <ConfirmActionDialog
            v-if="!picker"
            :busy="busy"
            :confirm-label="tr('common.confirm.media.removeConfirm')"
            :description="tr('common.confirm.media.removeDescription')"
            :open="Boolean(pendingDelete)"
            :title="pendingDelete ? tr('common.confirm.media.removeTitle', { name: pendingDelete.name }) : ''"
            confirm-variant="destructive"
            @cancel="pendingDelete = null"
            @confirm="confirmRemove"
            @update:open="(value) => !value && (pendingDelete = null)"
        />
    </section>
</template>
