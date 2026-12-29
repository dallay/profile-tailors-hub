<script lang="ts" setup>
import { Check, ImagePlus, Search } from '@lucide/vue';
import { computed, ref, useId, watch } from 'vue';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Spinner } from '@/components/ui/spinner';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { t } from '@/lib/locale';
import {
    imageFiles,
    type LibraryImage,
    type LibraryPage,
    type StockPhoto,
    uploadImage,
} from '@/features/social/domain/media';
import { cn } from '@/lib/utils';
import { post } from '@/lib/workspace-requests';

const open = defineModel<boolean>('open', { required: true });
const props = defineProps<{
    /** The workspace's media library endpoint. */
    path: string;
    /** The workspace's Unsplash endpoint, when the server has a key for it. */
    unsplash?: string;
    csrf: string;
    /** How many more images the post can take. */
    room: number;
    /** Images the post already has; they are shown as added. */
    attached: string[];
    initialSource?: 'library' | 'unsplash';
    /** Refreshes a media library; called even when the upload outlives this component. */
    invalidate: (path: string) => void;
}>();
const emit = defineEmits<{ add: [ids: string[]] }>();

type Source = 'library' | 'unsplash';
const source = ref<Source>('library');
const staged = ref<string[]>([]);
const over = computed(() => staged.value.length > props.room);

const files = ref<LibraryImage[]>([]);
const cursor = ref<string | null>(null);
const libraryState = ref<'idle' | 'loading' | 'error'>('idle');
const uploading = ref(0);
const uploadError = ref('');
const fileInput = ref<HTMLInputElement>();
const fileInputId = useId();

const query = ref('');
const photos = ref<StockPhoto[]>([]);
const photoPage = ref(1);
const photoState = ref<'idle' | 'loading' | 'error' | 'limited'>('idle');
const hasMorePhotos = ref(false);
/** Unsplash photo id → library id, once imported. */
const imported = ref<Record<string, string>>({});
const importing = ref<Record<string, boolean>>({});
let searchToken = 0;
let searchTimer: ReturnType<typeof setTimeout> | undefined;

async function loadLibrary(more = false) {
    if (libraryState.value === 'loading') return;
    libraryState.value = 'loading';
    try {
        const after = more ? cursor.value : null;
        const response = await fetch(after ? `${props.path}?after=${after}` : props.path, {
            headers: { Accept: 'application/json' },
        });
        if (!response.ok) throw new Error(`Image library request failed with ${response.status}`);
        const page = (await response.json()) as LibraryPage;
        files.value = more ? [...files.value, ...page.files] : page.files;
        cursor.value = page.next_cursor;
        libraryState.value = 'idle';
    } catch {
        libraryState.value = 'error';
    }
}

async function searchPhotos(more = false) {
    if (!props.unsplash) return;
    const token = ++searchToken;
    const page = more ? photoPage.value + 1 : 1;
    photoState.value = 'loading';
    try {
        const params = new URLSearchParams({ query: query.value.trim(), page: String(page) });
        const response = await fetch(`${props.unsplash}?${params}`, { headers: { Accept: 'application/json' } });
        if (token !== searchToken) return;
        if (response.status === 429) {
            photoState.value = 'limited';
            return;
        }
        if (!response.ok) throw new Error(`Unsplash search failed with ${response.status}`);
        const { photos: found } = (await response.json()) as { photos: StockPhoto[] };
        if (token !== searchToken) return;
        photos.value = more ? [...photos.value, ...found] : found;
        photoPage.value = page;
        hasMorePhotos.value = found.length > 0;
        photoState.value = 'idle';
    } catch {
        if (token === searchToken) photoState.value = 'error';
    }
}

watch(query, () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => void searchPhotos(), 400);
});

function show(next: Source) {
    source.value = next;
    if (next === 'unsplash' && !photos.value.length && photoState.value === 'idle') void searchPhotos();
}

watch(
    open,
    (value) => {
        if (!value) return;
        staged.value = [];
        uploadError.value = '';
        void loadLibrary();
        show(props.initialSource === 'unsplash' && props.unsplash ? 'unsplash' : 'library');
    },
    { immediate: true },
);

function toggle(id: string) {
    staged.value = staged.value.includes(id) ? staged.value.filter((other) => other !== id) : [...staged.value, id];
}

function order(id: string) {
    const index = staged.value.indexOf(id);
    return index < 0 ? null : index + 1;
}

async function upload(list: File[]) {
    const images = imageFiles(list);
    uploadError.value = images.length < list.length ? t('Only JPEG and PNG images.', 'Solo imágenes JPEG y PNG.') : '';
    for (const file of images) {
        uploading.value++;
        try {
            const id = await uploadImage(props.path, props.csrf, file);
            staged.value = [...staged.value, id];
        } catch {
            uploadError.value = t(
                `${file.name} could not be uploaded. Use JPEG or PNG up to 5 MiB and 4096 px per side.`,
                `No se pudo subir ${file.name}. Usa JPEG o PNG de hasta 5 MiB y 4096 px por lado.`,
            );
        } finally {
            uploading.value--;
        }
    }
    if (images.length) {
        props.invalidate(props.path);
        await loadLibrary();
    }
}

function chooseFiles(event: Event) {
    const input = event.target as HTMLInputElement;
    const list = Array.from(input.files ?? []);
    input.value = '';
    void upload(list);
}

async function choosePhoto(photo: StockPhoto) {
    const existing = imported.value[photo.id];
    if (existing) {
        toggle(existing);
        return;
    }
    if (importing.value[photo.id] || !props.unsplash) return;
    importing.value = { ...importing.value, [photo.id]: true };
    try {
        const { id } = await post<{ id: string }>(props.unsplash, { id: photo.id }, props.csrf);
        imported.value = { ...imported.value, [photo.id]: id };
        staged.value = [...staged.value, id];
        props.invalidate(props.path);
    } catch {
        photoState.value = 'error';
    } finally {
        importing.value = { ...importing.value, [photo.id]: false };
    }
}

function photoChosen(photo: StockPhoto) {
    const id = imported.value[photo.id];
    return id !== undefined && staged.value.includes(id);
}

function confirm() {
    if (!staged.value.length || over.value) return;
    emit('add', staged.value);
    open.value = false;
}

const tileClass = (selected: boolean) =>
    cn(
        'group/tile relative block aspect-square overflow-hidden rounded-lg border bg-muted text-left outline-none transition focus-visible:ring-3 focus-visible:ring-ring/50',
        selected ? 'border-primary ring-2 ring-primary' : 'hover:border-ring',
    );
</script>

<template>
    <Dialog v-model:open="open">
        <DialogContent class="flex max-h-[88dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-3xl">
            <DialogHeader class="border-b px-5 py-4 pr-12">
                <DialogTitle>{{ t('Add images', 'Añadir imágenes') }}</DialogTitle>
                <DialogDescription>
                    {{
                        room > 0
                            ? t(`You can add up to ${room} more.`, `Puedes añadir hasta ${room} más.`)
                            : t(
                                  'This post has all the images it can take.',
                                  'Esta publicación ya tiene el máximo de imágenes.',
                              )
                    }}
                </DialogDescription>
            </DialogHeader>
            <Tabs
                :model-value="source"
                class="flex min-h-0 flex-1 flex-col gap-0"
                @update:model-value="show($event as Source)"
            >
                <div class="flex flex-wrap items-center justify-between gap-2 border-b px-5 py-2">
                    <TabsList variant="line">
                        <TabsTrigger value="library">{{ t('Library', 'Biblioteca') }}</TabsTrigger>
                        <TabsTrigger v-if="unsplash" value="unsplash">Unsplash</TabsTrigger>
                    </TabsList>
                    <template v-if="source === 'library'">
                        <label :for="fileInputId" class="sr-only">
                            {{ t('Image files to upload', 'Archivos de imagen para subir') }}
                        </label>
                        <input
                            :id="fileInputId"
                            ref="fileInput"
                            accept="image/jpeg,image/png"
                            class="sr-only"
                            multiple
                            tabindex="-1"
                            type="file"
                            @change="chooseFiles"
                        />
                        <Button :disabled="uploading > 0" size="sm" variant="outline" @click="fileInput?.click()">
                            <Spinner v-if="uploading" data-icon="inline-start" />
                            <ImagePlus v-else data-icon="inline-start" />
                            {{ t('Upload from computer', 'Subir desde el equipo') }}
                        </Button>
                    </template>
                </div>

                <TabsContent class="min-h-0 flex-1 overflow-y-auto p-5" value="library">
                    <p v-if="uploadError" class="mb-3 text-sm text-destructive" role="alert">{{ uploadError }}</p>
                    <p
                        v-if="libraryState === 'error'"
                        class="flex items-center gap-2 text-sm text-destructive"
                        role="alert"
                    >
                        {{ t('Could not load images.', 'No se pudieron cargar las imágenes.') }}
                        <Button size="sm" variant="outline" @click="loadLibrary()">{{
                            t('Retry', 'Reintentar')
                        }}</Button>
                    </p>
                    <Empty v-else-if="libraryState === 'idle' && !files.length" class="border border-dashed">
                        <EmptyHeader>
                            <EmptyTitle>{{ t('No images yet', 'Todavía no hay imágenes') }}</EmptyTitle>
                            <EmptyDescription>
                                {{
                                    t(
                                        'Upload from your computer or drop images on the post.',
                                        'Sube desde tu equipo o suelta imágenes sobre la publicación.',
                                    )
                                }}
                            </EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                    <ul v-else class="grid grid-cols-3 gap-3 sm:grid-cols-4">
                        <li v-for="file in files" :key="file.id">
                            <button
                                :aria-pressed="order(file.id) !== null"
                                :class="tileClass(order(file.id) !== null)"
                                :disabled="attached.includes(file.id)"
                                type="button"
                                @click="toggle(file.id)"
                            >
                                <img :src="path + '/' + file.id" alt="" class="size-full object-cover" loading="lazy" />
                                <span class="sr-only">{{ file.name }}</span>
                                <span
                                    v-if="order(file.id) !== null"
                                    aria-hidden="true"
                                    class="absolute top-1.5 right-1.5 grid size-6 place-items-center rounded-full bg-primary text-xs font-semibold text-primary-foreground"
                                    >{{ order(file.id) }}</span
                                >
                                <span
                                    v-else-if="attached.includes(file.id)"
                                    class="absolute inset-0 grid place-items-center bg-background/70 text-xs font-medium"
                                >
                                    <span class="inline-flex items-center gap-1"
                                        ><Check class="size-3.5" />{{ t('In post', 'En la publicación') }}</span
                                    >
                                </span>
                                <span
                                    v-if="file.credit_name"
                                    class="absolute inset-x-0 bottom-0 truncate bg-black/55 px-1.5 py-0.5 text-[0.625rem] text-white"
                                    >{{ file.credit_name }} · Unsplash</span
                                >
                            </button>
                        </li>
                    </ul>
                    <output v-if="libraryState === 'loading'" class="flex justify-center py-4">
                        <Spinner aria-hidden="true" /><span class="sr-only">{{
                            t('Loading images…', 'Cargando imágenes…')
                        }}</span>
                    </output>
                    <div v-else-if="cursor" class="flex justify-center pt-4">
                        <Button size="sm" variant="outline" @click="loadLibrary(true)">{{
                            t('Load more', 'Cargar más')
                        }}</Button>
                    </div>
                </TabsContent>

                <TabsContent
                    v-if="unsplash"
                    class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-5"
                    value="unsplash"
                >
                    <InputGroup>
                        <InputGroupAddon><Search /></InputGroupAddon>
                        <InputGroupInput
                            v-model="query"
                            :aria-label="t('Search Unsplash', 'Buscar en Unsplash')"
                            :placeholder="t('Search free photos', 'Buscar fotos gratuitas')"
                            type="search"
                        />
                    </InputGroup>
                    <p v-if="photoState === 'limited'" class="text-sm text-destructive" role="alert">
                        {{
                            t(
                                'Unsplash is busy for this workspace. Try again in a few minutes.',
                                'Unsplash está saturado para este espacio. Inténtalo en unos minutos.',
                            )
                        }}
                    </p>
                    <p v-else-if="photoState === 'error'" class="text-sm text-destructive" role="alert">
                        {{ t('Unsplash did not answer. Try again.', 'Unsplash no respondió. Inténtalo de nuevo.') }}
                    </p>
                    <ul class="grid grid-cols-2 gap-3 sm:grid-cols-3">
                        <li v-for="photo in photos" :key="photo.id" class="flex min-w-0 flex-col gap-1">
                            <button
                                :aria-pressed="photoChosen(photo)"
                                :class="tileClass(photoChosen(photo))"
                                :style="{ backgroundColor: photo.color ?? undefined }"
                                type="button"
                                @click="choosePhoto(photo)"
                            >
                                <img
                                    :alt="photo.description ?? ''"
                                    :src="photo.thumb"
                                    class="size-full object-cover"
                                    loading="lazy"
                                />
                                <output
                                    v-if="importing[photo.id]"
                                    class="absolute inset-0 grid place-items-center bg-background/60"
                                    ><Spinner aria-hidden="true" /><span class="sr-only">{{
                                        t('Adding…', 'Añadiendo…')
                                    }}</span></output
                                >
                                <span
                                    v-else-if="imported[photo.id] && order(imported[photo.id]) !== null"
                                    class="absolute top-1.5 right-1.5 grid size-6 place-items-center rounded-full bg-primary text-xs font-semibold text-primary-foreground"
                                    >{{ order(imported[photo.id]) }}</span
                                >
                            </button>
                            <a
                                :href="photo.credit_url"
                                class="truncate text-xs text-muted-foreground hover:text-foreground hover:underline"
                                rel="noopener noreferrer"
                                target="_blank"
                                >{{ photo.credit_name }}</a
                            >
                        </li>
                    </ul>
                    <output v-if="photoState === 'loading'" class="flex justify-center py-4">
                        <Spinner aria-hidden="true" /><span class="sr-only">{{ t('Searching…', 'Buscando…') }}</span>
                    </output>
                    <div v-else-if="photos.length && hasMorePhotos" class="flex justify-center">
                        <Button size="sm" variant="outline" @click="searchPhotos(true)">{{
                            t('Load more', 'Cargar más')
                        }}</Button>
                    </div>
                    <p class="text-xs text-muted-foreground">
                        {{ t('Photos from', 'Fotos de') }}
                        <a
                            class="underline hover:text-foreground"
                            href="https://unsplash.com/?utm_source=profile_tailors&utm_medium=referral"
                            rel="noopener noreferrer"
                            target="_blank"
                            >Unsplash</a
                        >.
                        {{
                            t(
                                'Choosing one copies it to your library with its author’s credit.',
                                'Al elegir una se copia a tu biblioteca con el crédito de su autor.',
                            )
                        }}
                    </p>
                </TabsContent>
            </Tabs>
            <DialogFooter class="items-center border-t px-5 py-3 sm:justify-between">
                <p
                    :class="cn('text-sm text-muted-foreground', over && 'font-medium text-destructive')"
                    aria-live="polite"
                >
                    {{
                        over
                            ? t(`Choose at most ${room}.`, `Elige como máximo ${room}.`)
                            : t(`${staged.length} selected`, `${staged.length} seleccionadas`)
                    }}
                </p>
                <div class="flex gap-2">
                    <Button variant="ghost" @click="open = false">{{ t('Cancel', 'Cancelar') }}</Button>
                    <Button :disabled="!staged.length || over || uploading > 0" @click="confirm">
                        {{
                            staged.length > 1
                                ? t(`Add ${staged.length} images`, `Añadir ${staged.length} imágenes`)
                                : t('Add image', 'Añadir imagen')
                        }}
                    </Button>
                </div>
            </DialogFooter>
        </DialogContent>
    </Dialog>
</template>
