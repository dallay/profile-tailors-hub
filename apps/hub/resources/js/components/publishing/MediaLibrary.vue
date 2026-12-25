<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref, useId } from 'vue';
import { ImagePlus, Trash2 } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';
import { post } from '@/lib/workspace-requests';

export type MediaFile = {
    id: string;
    name: string;
    size: number;
    attached: boolean;
    visibility: 'private' | 'workspace';
    author: string;
    mine: boolean;
    can_delete: boolean;
};
const props = defineProps<{
    files: MediaFile[];
    path: string;
    csrf: string;
    picker?: boolean;
    selected?: string;
}>();
const emit = defineEmits<{ choose: [id: string] }>();
const busy = ref(false),
    message = ref('');
const input = ref<HTMLInputElement>();
const uploadInputId = useId();
async function upload() {
    const file = input.value?.files?.[0];
    if (!file || busy.value) return;
    input.value!.value = '';
    busy.value = true;
    message.value = '';
    try {
        if (file.size > 5 * 1024 * 1024) throw new Error();
        const data = new FormData();
        data.append('image', file);
        const response = await fetch(props.path, {
            method: 'POST',
            headers: { Accept: 'application/json', 'X-CSRF-TOKEN': props.csrf },
            body: data,
        });
        if (!response.ok) throw new Error();
        const { id } = await response.json();
        router.reload({
            only: ['media'],
            onSuccess: () => {
                if (props.picker) emit('choose', id);
            },
        });
    } catch {
        message.value = t(
            'Upload failed. Choose a valid JPEG or PNG up to 5 MiB and 4096 px per side.',
            'No se pudo subir. Usa JPEG o PNG de hasta 5 MiB y 4096 px por lado.',
        );
    } finally {
        busy.value = false;
    }
}
async function remove(file: MediaFile) {
    if (busy.value || !window.confirm(t('Remove this image?', '¿Eliminar esta imagen?'))) return;
    busy.value = true;
    message.value = '';
    try {
        await post(props.path + '/' + file.id + '/delete', {}, props.csrf);
        router.reload({ only: ['media'] });
    } catch {
        message.value = t(
            'Cannot remove this file. Check whether it is in use.',
            'No se puede eliminar. Comprueba si está en uso.',
        );
    } finally {
        busy.value = false;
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
                type="file"
                name="image"
                accept="image/jpeg,image/png"
                class="sr-only peer"
                @change="upload"
            />
            <Button
                type="button"
                size="sm"
                variant="outline"
                class="peer-focus-visible:ring-2 peer-focus-visible:ring-ring peer-focus-visible:ring-offset-2"
                :disabled="busy"
                @click="input?.click()"
                ><ImagePlus data-icon="inline-start" />{{ t('Upload image', 'Subir imagen') }}</Button
            >
        </div>
        <p v-if="message" role="alert" class="text-sm text-brand-destructive-text">{{ message }}</p>
        <Empty v-if="!files.length">
            <EmptyHeader>
                <EmptyTitle>{{ t('No images yet', 'Todavía no hay imágenes') }}</EmptyTitle>
                <EmptyDescription>
                    {{ t('Images shared with this workspace', 'Imágenes compartidas en este espacio') }}
                    · JPEG / PNG · 5 MiB
                </EmptyDescription>
            </EmptyHeader>
        </Empty>
        <div
            v-else
            class="grid grid-cols-2 gap-3"
            :class="cn(picker && 'max-h-52 overflow-y-auto sm:grid-cols-3', !picker && 'sm:grid-cols-3 lg:grid-cols-5')"
        >
            <article
                v-for="file in files"
                :key="file.id"
                class="min-w-0 overflow-hidden rounded-lg border"
                :class="cn(selected === file.id && 'border-primary')"
            >
                <button
                    class="block w-full text-left hover:bg-muted"
                    :aria-pressed="selected === file.id"
                    @click="emit('choose', file.id)"
                >
                    <img
                        :src="path + '/' + file.id"
                        alt=""
                        loading="lazy"
                        class="aspect-video w-full bg-muted object-contain"
                    />
                    <span class="block truncate px-2 pt-1 text-sm">{{ file.name }}</span>
                </button>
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
                    <span v-if="file.attached">{{ t('In use', 'En uso') }}</span>
                    <Button
                        v-else-if="file.can_delete"
                        size="icon"
                        variant="ghost"
                        :aria-label="t('Remove ', 'Eliminar ') + file.name"
                        :disabled="busy"
                        @click="remove(file)"
                        ><Trash2
                    /></Button>
                </div>
            </article>
        </div>
    </section>
</template>
