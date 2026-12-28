<script lang="ts" setup>
import { router } from '@inertiajs/vue3';
import { computed, reactive, ref, useId, watch } from 'vue';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from '@/components/ui/item';
import { language, t } from '@/lib/locale';
import {
    blockerText,
    itemCount,
    keptSummary,
    movedSummary,
    statusText,
    type TransferBlocker,
    type TransferCounts,
    type TransferOverview,
    type TransferRequest,
    type UndoPreview,
} from '@/lib/publishing-transfers';
import { post, RequestError } from '@/lib/workspace-requests';

const props = defineProps<{ transfers: TransferOverview; workspaceId: string; csrf: string; owner: boolean }>();
const base = computed(() => `/w/${props.workspaceId}/publishing/transfers`);
const ids = { posts: useId(), ideas: useId(), media: useId() };
const kinds = reactive({ posts: false, ideas: false, media: false });
const preview = ref<TransferCounts>();
const busy = ref(false);
const message = ref('');
const undoing = ref<{ request: TransferRequest; preview: UndoPreview }>();
const confirmed = ref<TransferRequest>();

const own = computed(() => props.transfers.private);
// The server counts ideas with posts here, so name items rather than kinds.
const restored = computed(() =>
    words(itemCount((undoing.value?.preview.restore_posts ?? 0) + (undoing.value?.preview.restore_media ?? 0))),
);
const hasPrivate = computed(() => own.value.posts + own.value.ideas + own.value.media > 0);
const waiting = computed(() =>
    props.transfers.requests.find((request) => request.mine && request.status === 'pending'),
);
const choices = computed(() =>
    (['posts', 'ideas', 'media'] as const).map((kind) => ({
        kind,
        id: ids[kind],
        count: own.value[kind],
        label: {
            posts: t('Posts', 'Publicaciones'),
            ideas: t('Ideas', 'Ideas'),
            media: t('Images', 'Imágenes'),
        }[kind],
    })),
);

// A preview describes the selection it was made for.
watch(kinds, () => (preview.value = undefined));

function words(pair: readonly [string, string] | undefined, fallback = '') {
    return pair ? t(pair[0], pair[1]) : fallback;
}

function blocker(item: TransferBlocker) {
    return words(blockerText(item), item.code);
}

function date(seconds: number) {
    return new Date(seconds * 1000).toLocaleDateString(language.value, { dateStyle: 'medium' });
}

/** The blockers an approval found, which the server sends with its 409. */
function approvalBlockers(error: unknown): TransferBlocker[] {
    if (!(error instanceof RequestError) || error.status !== 409) return [];
    const preview = (error.body as { preview?: TransferCounts } | undefined)?.preview;
    return preview?.blockers ?? [];
}

function failure(error: unknown, onRequest: boolean) {
    const blocked = approvalBlockers(error);
    if (blocked.length)
        return (
            t('This request cannot be approved yet. ', 'Esta solicitud aún no se puede aprobar. ') +
            blocked.map(blocker).join(' ')
        );
    if (error instanceof RequestError && error.status === 409 && onRequest)
        return t(
            'This request changed in the meantime. The list now shows where it stands.',
            'Esta solicitud cambió mientras tanto. La lista ya muestra su estado actual.',
        );
    if (error instanceof RequestError && error.status === 409)
        return t(
            'Something changed since the preview. Preview again before sharing.',
            'Algo cambió desde la vista previa. Vuelve a revisarla antes de compartir.',
        );
    if (error instanceof RequestError && error.status === 403)
        return t('Only a workspace owner can do this.', 'Solo un propietario del espacio puede hacer esto.');
    return t('The request could not be completed.', 'No se pudo completar la solicitud.');
}

/** `onRequest` marks actions on a listed request, which another tab may already have decided. */
async function run(action: () => Promise<void>, onRequest = false) {
    if (busy.value) return;
    busy.value = true;
    message.value = '';
    try {
        await action();
    } catch (error) {
        message.value = failure(error, onRequest);
        if (onRequest) router.reload({ only: ['transfers', 'posts'] });
    } finally {
        busy.value = false;
    }
}

function refresh() {
    preview.value = undefined;
    Object.assign(kinds, { posts: false, ideas: false, media: false });
    router.reload({ only: ['transfers', 'posts'] });
}

const askPreview = () =>
    run(async () => {
        const answer = await post<{ preview: TransferCounts }>(base.value, { ...kinds, dry_run: true }, props.csrf);
        preview.value = answer.preview;
    });

const share = () =>
    run(async () => {
        // A failed share must be previewed again before it can be retried.
        preview.value = undefined;
        await post(base.value, { ...kinds, dry_run: false }, props.csrf);
        refresh();
    });

const decide = (request: TransferRequest, approve: boolean) =>
    run(async () => {
        await post(`${base.value}/${request.id}`, { approve }, props.csrf);
        refresh();
    }, true);

const previewUndo = (request: TransferRequest) =>
    run(async () => {
        const answer = await post<UndoPreview>(`${base.value}/${request.id}/undo`, { dry_run: true }, props.csrf);
        undoing.value = { request, preview: answer };
        confirmed.value = request;
    }, true);

const undo = () =>
    run(async () => {
        // The dialog clears `undoing` as it closes, which can happen before this click handler.
        const request = confirmed.value;
        undoing.value = undefined;
        confirmed.value = undefined;
        if (!request) return;
        await post(`${base.value}/${request.id}/undo`, { dry_run: false }, props.csrf);
        refresh();
    }, true);
</script>

<template>
    <Card aria-labelledby="workspace-sharing-title" class="max-w-3xl">
        <CardHeader>
            <CardTitle id="workspace-sharing-title" as="h2"
                >{{ t('Workspace sharing', 'Compartir con el espacio de trabajo') }}
            </CardTitle>
            <CardDescription
                >{{
                    t(
                        'Posts, ideas and images you made before sharing existed are private to you, owners included. You can share them with this workspace.',
                        'Las publicaciones, ideas e imágenes que creaste antes de que existiera compartir son privadas para ti, incluso para los propietarios. Puedes compartirlas con este espacio.',
                    )
                }}
            </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-5">
            <p v-if="!hasPrivate" class="text-sm text-muted-foreground">
                {{
                    t(
                        'You have no private posts, ideas or images here.',
                        'No tienes publicaciones, ideas ni imágenes privadas aquí.',
                    )
                }}
            </p>
            <output v-else-if="waiting" class="block text-sm">
                <Badge variant="secondary">{{ words(statusText('pending')) }}</Badge>
                {{
                    t(
                        `You asked to share ${words(movedSummary(waiting.preview))}.`,
                        `Pediste compartir ${words(movedSummary(waiting.preview))}.`,
                    )
                }}
            </output>
            <div v-else class="grid gap-4">
                <FieldSet>
                    <FieldLegend variant="label">{{ t('What to share', 'Qué compartir') }}</FieldLegend>
                    <FieldGroup class="gap-3">
                        <Field v-for="choice in choices" :key="choice.kind" orientation="horizontal">
                            <Checkbox
                                :id="choice.id"
                                v-model="kinds[choice.kind]"
                                :disabled="choice.count === 0 || busy"
                            />
                            <FieldLabel
                                :for="choice.id"
                                :text="`${choice.label} (${choice.count})`"
                                class="font-normal"
                            />
                        </Field>
                    </FieldGroup>
                </FieldSet>
                <div v-if="preview" aria-live="polite" class="grid gap-2 rounded-lg border p-3 text-sm">
                    <p>{{ t('Moves: ', 'Se mueven: ') + words(movedSummary(preview)) }}</p>
                    <ul
                        v-if="preview.blockers.length"
                        class="grid list-disc gap-1 ps-5 text-brand-destructive-text"
                        role="alert"
                    >
                        <li v-for="item in preview.blockers" :key="item.code">{{ blocker(item) }}</li>
                    </ul>
                    <p v-if="preview.connections + preview.schedules > 0" class="text-muted-foreground">
                        {{
                            t(
                                'Your connections and posting schedules stay private until channel accounts arrive.',
                                'Tus conexiones y horarios de publicación siguen privados hasta que lleguen las cuentas de canal.',
                            )
                        }}
                    </p>
                    <p v-if="!owner && !preview.blockers.length" class="text-muted-foreground">
                        {{
                            t(
                                'A workspace owner approves before anything moves.',
                                'Un propietario del espacio lo aprueba antes de mover nada.',
                            )
                        }}
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <Button :disabled="busy" type="button" variant="outline" @click="askPreview"
                        >{{ t('Preview', 'Vista previa') }}
                    </Button>
                    <Button :disabled="busy || !preview || preview.blockers.length > 0" type="button" @click="share"
                        >{{
                            owner
                                ? t('Share with workspace', 'Compartir con el espacio')
                                : t('Ask to share', 'Pedir compartir')
                        }}
                    </Button>
                </div>
            </div>

            <p v-if="message" class="text-sm text-brand-destructive-text" role="alert">{{ message }}</p>

            <ItemGroup
                v-if="transfers.requests.length"
                :aria-label="t('Sharing requests', 'Solicitudes para compartir')"
            >
                <Item
                    v-for="request in transfers.requests"
                    :key="request.id"
                    role="listitem"
                    size="sm"
                    variant="outline"
                >
                    <ItemContent>
                        <ItemTitle>{{ request.mine ? t('You', 'Tú') : request.author }}</ItemTitle>
                        <ItemDescription class="flex flex-wrap items-center gap-2">
                            <span>{{ words(movedSummary(request.preview)) }}</span>
                            <Badge :variant="request.status === 'pending' ? 'secondary' : 'outline'"
                                >{{ words(statusText(request.status)) }}
                            </Badge>
                            <span>{{ t('Asked ', 'Pedida el ') + date(request.requested_at) }}</span>
                        </ItemDescription>
                    </ItemContent>
                    <ItemActions v-if="request.can_decide || request.can_undo" class="flex-wrap">
                        <template v-if="request.can_decide">
                            <Button :disabled="busy" size="sm" @click="decide(request, true)"
                                >{{ t('Approve', 'Aprobar') }}
                            </Button>
                            <Button :disabled="busy" size="sm" variant="outline" @click="decide(request, false)"
                                >{{ t('Reject', 'Rechazar') }}
                            </Button>
                        </template>
                        <Button
                            v-if="request.can_undo"
                            :disabled="busy"
                            size="sm"
                            variant="outline"
                            @click="previewUndo(request)"
                            >{{ t('Undo', 'Deshacer') }}
                        </Button>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </CardContent>
    </Card>

    <AlertDialog :open="!!undoing" @update:open="(open) => !open && (undoing = undefined)">
        <AlertDialogContent v-if="undoing">
            <AlertDialogHeader>
                <AlertDialogTitle
                    >{{ t('Make these private again?', '¿Volver a hacerlos privados?') }}
                </AlertDialogTitle>
                <AlertDialogDescription class="grid gap-2">
                    <span>{{
                        t(
                            `Private again for ${undoing.request.mine ? 'you' : undoing.request.author}: ${restored}.`,
                            `Vuelve a ser privado para ${undoing.request.mine ? 'ti' : undoing.request.author}: ${restored}.`,
                        )
                    }}</span>
                    <span v-if="keptSummary(undoing.preview)">{{ words(keptSummary(undoing.preview)) }}</span>
                    <span
                        v-for="item in undoing.preview.blockers"
                        :key="item.code"
                        class="text-brand-destructive-text"
                        role="alert"
                        >{{ blocker(item) }}</span
                    >
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('Keep shared', 'Mantener compartido') }}</AlertDialogCancel>
                <AlertDialogAction :disabled="undoing.preview.blockers.length > 0" @click="undo"
                    >{{ t('Make private', 'Hacer privado') }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
