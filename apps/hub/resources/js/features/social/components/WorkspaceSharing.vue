<script lang="ts" setup>
import { router } from '@inertiajs/vue3';
import { computed, reactive, ref, useId, watch } from 'vue';
import { useI18n } from 'vue-i18n';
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
import {
    blockerText,
    itemCount,
    keptSummary,
    type Message,
    movedSummary,
    statusText,
    type TransferBlocker,
    type TransferCounts,
    type TransferOverview,
    type TransferRequest,
    type UndoPreview,
} from '@/features/social/domain/transfers';
import { post, RequestError } from '@/lib/workspace-requests';

const props = defineProps<{ transfers: TransferOverview; workspaceId: string; csrf: string; owner: boolean }>();
const { t, locale } = useI18n();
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
    say(itemCount((undoing.value?.preview.restore_posts ?? 0) + (undoing.value?.preview.restore_media ?? 0))),
);
const kept = computed(() => (undoing.value ? keptSummary(undoing.value.preview)?.map(say).join(' ') : undefined));
const hasPrivate = computed(() => own.value.posts + own.value.ideas + own.value.media > 0);
const waiting = computed(() =>
    props.transfers.requests.find((request) => request.mine && request.status === 'pending'),
);
const choices = computed(() =>
    (['posts', 'ideas', 'media'] as const).map((kind) => ({
        kind,
        id: ids[kind],
        count: own.value[kind],
        label: t(`social.workspaceSharing.kinds.${kind}`),
    })),
);

// A preview describes the selection it was made for.
watch(kinds, () => (preview.value = undefined));

function say(message: Message) {
    return message.count === undefined
        ? t(message.key, message.params ?? {})
        : t(message.key, message.params ?? {}, message.count);
}

function summary(counts: Pick<TransferCounts, 'posts' | 'ideas' | 'media'>) {
    return movedSummary(counts).map(say).join(' · ');
}

function blocker(item: TransferBlocker) {
    const message = blockerText(item);
    return message ? say(message) : item.code;
}

function date(seconds: number) {
    return new Date(seconds * 1000).toLocaleDateString(locale.value, { dateStyle: 'medium' });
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
        return t('social.workspaceSharing.failure.blocked', { blockers: blocked.map(blocker).join(' ') });
    if (error instanceof RequestError && error.status === 409 && onRequest)
        return t('social.workspaceSharing.failure.requestChanged');
    if (error instanceof RequestError && error.status === 409)
        return t('social.workspaceSharing.failure.previewChanged');
    if (error instanceof RequestError && error.status === 403) return t('social.workspaceSharing.failure.forbidden');
    return t('social.workspaceSharing.failure.other');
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
            <CardTitle id="workspace-sharing-title" as="h2">{{ t('social.workspaceSharing.title') }} </CardTitle>
            <CardDescription>{{ t('social.workspaceSharing.description') }} </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-5">
            <p v-if="!hasPrivate" class="text-sm text-muted-foreground">
                {{ t('social.workspaceSharing.noPrivate') }}
            </p>
            <output v-else-if="waiting" class="block text-sm">
                <Badge variant="secondary">{{ say(statusText('pending')) }}</Badge>
                {{ t('social.workspaceSharing.askedToShare', { summary: summary(waiting.preview) }) }}
            </output>
            <div v-else class="grid gap-4">
                <FieldSet>
                    <FieldLegend variant="label">{{ t('social.workspaceSharing.whatToShare') }}</FieldLegend>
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
                    <p>{{ t('social.workspaceSharing.moves', { summary: summary(preview) }) }}</p>
                    <ul v-if="preview.blockers.length" class="grid list-disc gap-1 ps-5 text-destructive" role="alert">
                        <li v-for="item in preview.blockers" :key="item.code">{{ blocker(item) }}</li>
                    </ul>
                    <p v-if="preview.connections + preview.schedules > 0" class="text-muted-foreground">
                        {{ t('social.workspaceSharing.connectionsStayPrivate') }}
                    </p>
                    <p v-if="!owner && !preview.blockers.length" class="text-muted-foreground">
                        {{ t('social.workspaceSharing.ownerApproves') }}
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <Button :disabled="busy" type="button" variant="outline" @click="askPreview"
                        >{{ t('social.workspaceSharing.preview') }}
                    </Button>
                    <Button :disabled="busy || !preview || preview.blockers.length > 0" type="button" @click="share"
                        >{{
                            owner
                                ? t('social.workspaceSharing.shareWithWorkspace')
                                : t('social.workspaceSharing.askToShare')
                        }}
                    </Button>
                </div>
            </div>

            <p v-if="message" class="text-sm text-destructive" role="alert">{{ message }}</p>

            <ItemGroup v-if="transfers.requests.length" :aria-label="t('social.workspaceSharing.requests')">
                <Item
                    v-for="request in transfers.requests"
                    :key="request.id"
                    role="listitem"
                    size="sm"
                    variant="outline"
                >
                    <ItemContent>
                        <ItemTitle>{{ request.mine ? t('social.workspaceSharing.you') : request.author }}</ItemTitle>
                        <ItemDescription class="flex flex-wrap items-center gap-2">
                            <span>{{ summary(request.preview) }}</span>
                            <Badge :variant="request.status === 'pending' ? 'secondary' : 'outline'"
                                >{{ say(statusText(request.status)) }}
                            </Badge>
                            <span>{{ t('social.workspaceSharing.asked', { date: date(request.requested_at) }) }}</span>
                        </ItemDescription>
                    </ItemContent>
                    <ItemActions v-if="request.can_decide || request.can_undo" class="flex-wrap">
                        <template v-if="request.can_decide">
                            <Button :disabled="busy" size="sm" @click="decide(request, true)"
                                >{{ t('social.workspaceSharing.approve') }}
                            </Button>
                            <Button :disabled="busy" size="sm" variant="outline" @click="decide(request, false)"
                                >{{ t('social.workspaceSharing.reject') }}
                            </Button>
                        </template>
                        <Button
                            v-if="request.can_undo"
                            :disabled="busy"
                            size="sm"
                            variant="outline"
                            @click="previewUndo(request)"
                            >{{ t('social.workspaceSharing.undo') }}
                        </Button>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </CardContent>
    </Card>

    <AlertDialog :open="!!undoing" @update:open="(open) => !open && (undoing = undefined)">
        <AlertDialogContent v-if="undoing">
            <AlertDialogHeader>
                <AlertDialogTitle>{{ t('social.workspaceSharing.undoDialog.title') }} </AlertDialogTitle>
                <AlertDialogDescription class="grid gap-2">
                    <span>{{
                        undoing.request.mine
                            ? t('social.workspaceSharing.undoDialog.privateAgainForYou', { items: restored })
                            : t('social.workspaceSharing.undoDialog.privateAgainFor', {
                                  author: undoing.request.author,
                                  items: restored,
                              })
                    }}</span>
                    <span v-if="kept">{{ kept }}</span>
                    <span
                        v-for="item in undoing.preview.blockers"
                        :key="item.code"
                        class="text-destructive"
                        role="alert"
                        >{{ blocker(item) }}</span
                    >
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('social.workspaceSharing.undoDialog.keepShared') }}</AlertDialogCancel>
                <AlertDialogAction :disabled="undoing.preview.blockers.length > 0" @click="undo"
                    >{{ t('social.workspaceSharing.undoDialog.makePrivate') }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
