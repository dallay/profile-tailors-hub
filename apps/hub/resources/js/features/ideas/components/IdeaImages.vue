<script lang="ts" setup>
import { ImagePlus, X } from '@lucide/vue';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { cn } from '@/lib/utils';

const props = defineProps<{
    workspaceId: string;
    csrfToken: string;
    /** Why images cannot be added now, shown in place of the drop area. */
    unavailable?: string | null;
}>();
const images = defineModel<string[]>({ required: true });
/** Whether files are still on their way to the library; the editor waits for them. */
const uploading = defineModel<boolean>('uploading', { default: false });

/** The server's limits: twenty images an idea, five MiB a file, JPEG or PNG. */
const MAX_IMAGES = 20;
const MAX_BYTES = 5 * 1024 * 1024;
const TYPES = ['image/jpeg', 'image/png'];

const { t } = useI18n();
const input = ref<HTMLInputElement | null>(null);
const dragging = ref(false);
const failure = ref<string | null>(null);
const library = computed(() => `/w/${props.workspaceId}/media`);
const full = computed(() => images.value.length >= MAX_IMAGES);

async function upload(file: File): Promise<string> {
    if (!TYPES.includes(file.type)) throw new Error(t('ideas.images.notImage', { name: file.name }));
    if (file.size > MAX_BYTES) throw new Error(t('ideas.images.tooLarge', { name: file.name }));
    const data = new FormData();
    data.append('image', file);
    const response = await fetch(library.value, {
        method: 'POST',
        headers: { Accept: 'application/json', 'X-CSRF-TOKEN': props.csrfToken },
        body: data,
    });
    if (!response.ok) throw new Error(t('ideas.images.failed', { name: file.name }));
    return ((await response.json()) as { id: string }).id;
}

async function add(files: FileList | File[] | null | undefined) {
    const chosen = [...(files ?? [])].slice(0, MAX_IMAGES - images.value.length);
    if (!chosen.length || uploading.value) return;
    uploading.value = true;
    failure.value = null;
    try {
        for (const file of chosen) {
            const id = await upload(file);
            // The library hands back the file the author already had for the same bytes.
            if (!images.value.includes(id)) images.value = [...images.value, id];
        }
    } catch (reason) {
        failure.value = reason instanceof Error ? reason.message : t('ideas.images.failedGeneric');
    } finally {
        uploading.value = false;
        if (input.value) input.value.value = '';
    }
}

function drop(event: DragEvent) {
    dragging.value = false;
    void add(event.dataTransfer?.files);
}

function remove(id: string) {
    images.value = images.value.filter((image) => image !== id);
}
</script>

<template>
    <div class="flex flex-col gap-2">
        <ul v-if="images.length" class="grid grid-cols-4 gap-2 sm:grid-cols-5">
            <li v-for="(image, index) in images" :key="image" class="relative">
                <img
                    :alt="t('ideas.images.alt', { number: index + 1 })"
                    :src="`${library}/${image}`"
                    class="aspect-square w-full rounded-md border object-cover"
                    loading="lazy"
                />
                <Button
                    :aria-label="t('ideas.images.remove', { number: index + 1 })"
                    class="absolute top-1 right-1"
                    size="icon-xs"
                    type="button"
                    variant="secondary"
                    @click="remove(image)"
                >
                    <X />
                </Button>
            </li>
        </ul>
        <p v-if="unavailable" class="text-sm text-muted-foreground">{{ unavailable }}</p>
        <div
            v-else-if="!full"
            :class="
                cn(
                    'flex flex-col items-center justify-center gap-2 rounded-lg border border-dashed p-4 text-center text-sm text-muted-foreground transition-colors',
                    dragging && 'border-primary bg-accent',
                )
            "
            @dragleave="dragging = false"
            @dragover.prevent="dragging = true"
            @drop.prevent="drop"
        >
            <Spinner v-if="uploading" />
            <ImagePlus v-else aria-hidden="true" class="size-5" />
            <p>{{ uploading ? t('ideas.images.uploading') : t('ideas.images.drop') }}</p>
            <input
                ref="input"
                :aria-label="t('ideas.images.choose')"
                :accept="TYPES.join(',')"
                class="sr-only"
                multiple
                tabindex="-1"
                type="file"
                @change="add(($event.target as HTMLInputElement).files)"
            />
            <Button :disabled="uploading" size="sm" type="button" variant="outline" @click="input?.click()">
                {{ t('ideas.images.choose') }}
            </Button>
        </div>
        <Alert v-if="failure" variant="destructive">
            <AlertDescription>{{ failure }}</AlertDescription>
        </Alert>
    </div>
</template>
