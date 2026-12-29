<script lang="ts" setup>
import { ref, watch } from 'vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { Spinner } from '@/components/ui/spinner';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';
import { post, RequestError } from '@/lib/workspace-requests';

type Copy = { id: string; name: string; posts: number; provider: string | null; credit_name: string | null };

const open = defineModel<boolean>('open', { required: true });
const props = defineProps<{ path: string; file: string | null; csrf: string }>();
const emit = defineEmits<{ merged: [removed: number] }>();

const copies = ref<Copy[]>([]);
const keep = ref<string>();
const state = ref<'loading' | 'ready' | 'saving' | 'error'>('loading');
const error = ref('');

/** The copy most posts already use stays by default, so the fewest posts change. */
function preferred(list: Copy[]) {
    return [...list].sort((a, b) => b.posts - a.posts || Number(!!b.provider) - Number(!!a.provider))[0]?.id;
}

watch(
    () => [open.value, props.file] as const,
    async ([isOpen, file]) => {
        if (!isOpen || !file) return;
        state.value = 'loading';
        error.value = '';
        try {
            const response = await fetch(`${props.path}/${file}/duplicates`, {
                headers: { Accept: 'application/json' },
            });
            if (!response.ok) throw new Error(`Duplicate list request failed with ${response.status}`);
            copies.value = ((await response.json()) as { copies: Copy[] }).copies;
            keep.value = preferred(copies.value);
            state.value = 'ready';
        } catch {
            state.value = 'error';
            error.value = t('Could not load the copies.', 'No se pudieron cargar las copias.');
        }
    },
    { immediate: true },
);

async function merge() {
    if (!keep.value || state.value !== 'ready') return;
    state.value = 'saving';
    error.value = '';
    try {
        const { removed } = await post<{ removed: number }>(`${props.path}/${keep.value}/merge`, {}, props.csrf);
        emit('merged', removed);
        open.value = false;
    } catch (error_) {
        state.value = 'ready';
        error.value =
            error_ instanceof RequestError && error_.status === 409
                ? t(
                      'A post with one of these images is being sent right now. Try again in a minute.',
                      'Se está enviando una publicación con una de estas imágenes. Inténtalo en un minuto.',
                  )
                : t('Could not merge the images.', 'No se pudieron fusionar las imágenes.');
    }
}
</script>

<template>
    <Dialog v-model:open="open">
        <DialogContent class="sm:max-w-xl">
            <DialogHeader>
                <DialogTitle>{{ t('These images are identical', 'Estas imágenes son iguales') }}</DialogTitle>
                <DialogDescription>
                    {{
                        t(
                            'Choose the one to keep. Posts that use the others will use it instead and look exactly the same; the others are removed from your library.',
                            'Elige con cuál te quedas. Las publicaciones que usan las demás pasarán a usar esta y se verán exactamente igual; las demás se quitan de tu biblioteca.',
                        )
                    }}
                </DialogDescription>
            </DialogHeader>
            <output v-if="state === 'loading'" class="flex justify-center py-6">
                <Spinner aria-hidden="true" /><span class="sr-only">{{ t('Loading…', 'Cargando…') }}</span>
            </output>
            <RadioGroup
                v-else-if="copies.length"
                v-model="keep"
                :aria-label="t('Image to keep', 'Imagen que conservas')"
                class="grid gap-2"
            >
                <label
                    v-for="copy in copies"
                    :key="copy.id"
                    :for="'keep-' + copy.id"
                    :class="
                        cn(
                            'flex cursor-pointer items-center gap-3 rounded-lg border p-2 transition-colors hover:bg-muted/50',
                            keep === copy.id && 'border-primary bg-muted/40',
                        )
                    "
                >
                    <RadioGroupItem :id="'keep-' + copy.id" :value="copy.id" />
                    <img :src="path + '/' + copy.id" alt="" class="size-14 shrink-0 rounded-md border object-cover" />
                    <span class="flex min-w-0 flex-col">
                        <span class="truncate text-sm font-medium">{{ copy.name }}</span>
                        <span class="text-xs text-muted-foreground">
                            {{
                                copy.posts
                                    ? t(`In ${copy.posts} post(s)`, `En ${copy.posts} publicación(es)`)
                                    : t('Not in any post', 'No está en ninguna publicación')
                            }}
                            <template v-if="copy.credit_name"> · {{ copy.credit_name }} · Unsplash</template>
                        </span>
                    </span>
                </label>
            </RadioGroup>
            <Alert v-if="error" variant="destructive">
                <AlertDescription>{{ error }}</AlertDescription>
            </Alert>
            <DialogFooter>
                <Button variant="ghost" @click="open = false">{{ t('Cancel', 'Cancelar') }}</Button>
                <Button :disabled="state !== 'ready' || !keep" @click="merge">
                    <Spinner v-if="state === 'saving'" data-icon="inline-start" />
                    {{ t('Keep this one and merge', 'Quedarme con esta y fusionar') }}
                </Button>
            </DialogFooter>
        </DialogContent>
    </Dialog>
</template>
