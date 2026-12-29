<script lang="ts" setup>
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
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
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from '@/components/ui/item';
import { Switch } from '@/components/ui/switch';
import { language, t } from '@/lib/locale';
import {
    accountName,
    type ChannelAccount,
    membersRule,
    shareFailure,
    type ShareRequest,
    shareStatusText,
    switchNotice,
    waitingFor,
} from '@/features/social/domain/account-shares';
import { post, RequestError } from '@/lib/workspace-requests';

const props = defineProps<{
    accounts: ChannelAccount[];
    requests: ShareRequest[];
    workspaceId: string;
    csrf: string;
    owner: boolean;
}>();
const base = computed(() => `/w/${props.workspaceId}/publishing`);
const busy = ref(false);
const error = ref('');
const notice = ref('');
/** What the open confirmation would share: the reader's own account, or a member's request. */
const confirming = ref<{ name: string; run: () => Promise<void> }>();
/** The same action, kept apart because the dialog clears `confirming` before the click runs. */
const chosen = ref<() => Promise<void>>();

const own = computed(() => props.accounts.filter((account) => account.mine));
const shared = computed(() => props.accounts.filter((account) => account.visibility === 'workspace'));
const others = computed(() => props.requests.filter((request) => !request.mine));
const mine = computed(() => props.requests.filter((request) => request.mine));
const waiting = computed(() => others.value.filter((request) => request.status === 'pending'));

function words(pair: readonly [string, string]) {
    return t(pair[0], pair[1]);
}

function date(seconds: number) {
    return new Date(seconds * 1000).toLocaleDateString(language.value, { dateStyle: 'medium' });
}

function reload() {
    router.reload({ only: ['accounts', 'accountShares', 'channels'] });
}

/** Runs one action at a time; a failure says why, and a conflict reloads what changed. */
async function run(action: () => Promise<void>, done: readonly [string, string]) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    notice.value = '';
    try {
        await action();
        notice.value = words(done);
        reload();
    } catch (failure) {
        const status = failure instanceof RequestError ? failure.status : 0;
        error.value = words(shareFailure(status));
        if (status === 409 || status === 404) reload();
    } finally {
        busy.value = false;
    }
}

function share(account: ChannelAccount) {
    const send = () => post(`${base.value}/accounts/${account.id}/shares`, {}, props.csrf).then(() => undefined);
    if (!props.owner)
        return run(send, [
            'Request sent. An owner of this workspace decides.',
            'Solicitud enviada. Un propietario de este espacio decide.',
        ]);
    ask(words(accountName(account)), () => run(send, ['The account is now shared.', 'La cuenta ya está compartida.']));
}

function ask(name: string, action: () => Promise<void>) {
    confirming.value = { name, run: action };
    chosen.value = action;
}

function approve(request: ShareRequest) {
    ask(words(accountName(request)), () =>
        run(
            () =>
                post(`${base.value}/account-shares/${request.id}`, { approve: true }, props.csrf).then(() => undefined),
            ['The account is now shared.', 'La cuenta ya está compartida.'],
        ),
    );
}

const reject = (request: ShareRequest) =>
    run(
        () => post(`${base.value}/account-shares/${request.id}`, { approve: false }, props.csrf).then(() => undefined),
        ['Request rejected. The account stays private.', 'Solicitud rechazada. La cuenta sigue privada.'],
    );

const withdraw = (request: ShareRequest) =>
    run(
        () => post(`${base.value}/account-shares/${request.id}/delete`, {}, props.csrf).then(() => undefined),
        ['Request withdrawn. The account stays private.', 'Solicitud retirada. La cuenta sigue privada.'],
    );

/** Sets who may publish through a shared account. The request names the value, not a toggle, so a
 * page left open while another owner changed it never flips it the wrong way. */
const allowMembers = (account: ChannelAccount, membersCanPublish: boolean) =>
    run(
        () =>
            post(`${base.value}/accounts/${account.id}`, { members_can_publish: membersCanPublish }, props.csrf).then(
                () => undefined,
            ),
        switchNotice(membersCanPublish, accountName(account)),
    );

function confirm() {
    const action = chosen.value;
    confirming.value = undefined;
    chosen.value = undefined;
    void action?.();
}
</script>

<template>
    <Card :aria-busy="busy" aria-labelledby="account-sharing-title" class="max-w-3xl">
        <CardHeader>
            <CardTitle id="account-sharing-title" as="h2">{{ t('Channel accounts', 'Cuentas de canal') }}</CardTitle>
            <CardDescription
                >{{
                    owner
                        ? t(
                              'An account you connect is private to you. Share it so the workspace can publish through it; members publish through it only once you allow them.',
                              'Una cuenta que conectas es privada para ti. Compártela para que el espacio publique a través de ella; los miembros solo publican cuando tú lo permites.',
                          )
                        : t(
                              'An account you connect is private to you. You can ask an owner to share it with the workspace; you can always disconnect it.',
                              'Una cuenta que conectas es privada para ti. Puedes pedir a un propietario que la comparta con el espacio; siempre puedes desconectarla.',
                          )
                }}
            </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-5">
            <section aria-labelledby="own-accounts-title" class="grid gap-3">
                <h3 id="own-accounts-title" class="text-sm font-medium">{{ t('Your accounts', 'Tus cuentas') }}</h3>
                <p v-if="!own.length" class="text-sm text-muted-foreground">
                    {{
                        t(
                            'You have no connected accounts here. Use Connect at the top of this page.',
                            'No tienes cuentas conectadas aquí. Usa Conectar en la parte superior de esta página.',
                        )
                    }}
                </p>
                <ItemGroup v-else :aria-label="t('Your accounts', 'Tus cuentas')">
                    <Item v-for="account in own" :key="account.id" role="listitem" size="sm" variant="outline">
                        <ItemContent>
                            <ItemTitle>{{ words(accountName(account)) }}</ItemTitle>
                            <ItemDescription class="flex flex-wrap items-center gap-2">
                                <Badge :variant="account.visibility === 'workspace' ? 'secondary' : 'outline'"
                                    >{{
                                        account.visibility === 'workspace'
                                            ? t('Shared with the workspace', 'Compartida con el espacio')
                                            : t('Private to you', 'Privada para ti')
                                    }}
                                </Badge>
                                <Badge v-if="waitingFor(account, requests)" variant="secondary"
                                    >{{ words(shareStatusText('pending')) }}
                                </Badge>
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions class="flex-wrap">
                            <Button
                                v-if="waitingFor(account, requests)?.canWithdraw"
                                :disabled="busy"
                                size="sm"
                                variant="outline"
                                @click="withdraw(waitingFor(account, requests)!)"
                                >{{ t('Withdraw request', 'Retirar solicitud') }}
                            </Button>
                            <Button v-else-if="account.canShare" :disabled="busy" size="sm" @click="share(account)"
                                >{{
                                    owner
                                        ? t('Share with workspace', 'Compartir con el espacio')
                                        : t('Ask an owner to share', 'Pedir a un propietario que la comparta')
                                }}
                            </Button>
                        </ItemActions>
                    </Item>
                </ItemGroup>
            </section>

            <section aria-labelledby="shared-accounts-title" class="grid gap-3">
                <h3 id="shared-accounts-title" class="text-sm font-medium">
                    {{ t('Shared accounts', 'Cuentas compartidas') }}
                </h3>
                <p v-if="!shared.length" class="text-sm text-muted-foreground">
                    {{
                        t('This workspace shares no accounts yet.', 'Este espacio todavía no comparte ninguna cuenta.')
                    }}
                </p>
                <ItemGroup v-else :aria-label="t('Shared accounts', 'Cuentas compartidas')">
                    <Item v-for="account in shared" :key="account.id" role="listitem" size="sm" variant="outline">
                        <ItemContent>
                            <ItemTitle>{{ words(accountName(account)) }}</ItemTitle>
                            <Field v-if="account.canManage" class="mt-1" orientation="horizontal">
                                <Switch
                                    :id="`members-can-publish-${account.id}`"
                                    :aria-describedby="`members-can-publish-${account.id}-help`"
                                    :disabled="busy"
                                    :model-value="account.membersCanPublish"
                                    @update:model-value="(value: boolean) => allowMembers(account, value)"
                                />
                                <FieldContent>
                                    <FieldLabel
                                        :for="`members-can-publish-${account.id}`"
                                        :text="
                                            t(
                                                `Members can publish through ${accountName(account)[0]}`,
                                                `Los miembros pueden publicar a través de ${accountName(account)[1]}`,
                                            )
                                        "
                                    />
                                    <FieldDescription :id="`members-can-publish-${account.id}-help`"
                                        >{{
                                            t(
                                                'Owners always can. When this is off, posts members scheduled through it are not sent.',
                                                'Los propietarios siempre pueden. Si está desactivado, no se envían las publicaciones que los miembros programaron a través de ella.',
                                            )
                                        }}
                                    </FieldDescription>
                                </FieldContent>
                            </Field>
                            <ItemDescription v-else>
                                <Badge :variant="account.membersCanPublish ? 'secondary' : 'outline'"
                                    >{{ words(membersRule(account.membersCanPublish)) }}
                                </Badge>
                            </ItemDescription>
                        </ItemContent>
                    </Item>
                </ItemGroup>
            </section>

            <section v-if="owner" aria-labelledby="member-requests-title" class="grid gap-3">
                <h3 id="member-requests-title" class="text-sm font-medium">
                    {{ t('Requests from members', 'Solicitudes de miembros') }}
                </h3>
                <p v-if="!waiting.length" class="text-sm text-muted-foreground">
                    {{ t('No requests are waiting.', 'No hay solicitudes pendientes.') }}
                </p>
                <ItemGroup v-if="others.length" :aria-label="t('Requests from members', 'Solicitudes de miembros')">
                    <Item v-for="request in others" :key="request.id" role="listitem" size="sm" variant="outline">
                        <ItemContent>
                            <ItemTitle>{{ words(accountName(request)) }}</ItemTitle>
                            <ItemDescription class="flex flex-wrap items-center gap-2">
                                <span>{{ request.requester }}</span>
                                <Badge :variant="request.status === 'pending' ? 'secondary' : 'outline'"
                                    >{{ words(shareStatusText(request.status)) }}
                                </Badge>
                                <span>{{ t('Asked ', 'Pedida el ') + date(request.requestedAt) }}</span>
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions v-if="request.canDecide" class="flex-wrap">
                            <Button :disabled="busy" size="sm" @click="approve(request)"
                                >{{ t('Approve', 'Aprobar') }}
                            </Button>
                            <Button :disabled="busy" size="sm" variant="outline" @click="reject(request)"
                                >{{ t('Reject', 'Rechazar') }}
                            </Button>
                        </ItemActions>
                    </Item>
                </ItemGroup>
            </section>

            <section v-if="mine.length" aria-labelledby="own-requests-title" class="grid gap-3">
                <h3 id="own-requests-title" class="text-sm font-medium">
                    {{ t('Your requests', 'Tus solicitudes') }}
                </h3>
                <ItemGroup :aria-label="t('Your requests', 'Tus solicitudes')">
                    <Item v-for="request in mine" :key="request.id" role="listitem" size="sm" variant="outline">
                        <ItemContent>
                            <ItemTitle>{{ words(accountName(request)) }}</ItemTitle>
                            <ItemDescription class="flex flex-wrap items-center gap-2">
                                <Badge :variant="request.status === 'pending' ? 'secondary' : 'outline'"
                                    >{{ words(shareStatusText(request.status)) }}
                                </Badge>
                                <span>{{ t('Asked ', 'Pedida el ') + date(request.requestedAt) }}</span>
                                <span v-if="request.decidedAt">{{
                                    t('Answered ', 'Respondida el ') + date(request.decidedAt)
                                }}</span>
                            </ItemDescription>
                        </ItemContent>
                    </Item>
                </ItemGroup>
            </section>

            <p v-if="error" class="text-sm text-destructive" role="alert">{{ error }}</p>
            <output v-else-if="notice" class="block text-sm">{{ notice }}</output>
        </CardContent>
    </Card>

    <AlertDialog :open="!!confirming" @update:open="(open) => !open && (confirming = undefined)">
        <AlertDialogContent v-if="confirming">
            <AlertDialogHeader>
                <AlertDialogTitle
                    >{{
                        t(
                            `Share ${confirming.name} with the workspace?`,
                            `¿Compartir ${confirming.name} con el espacio?`,
                        )
                    }}
                </AlertDialogTitle>
                <AlertDialogDescription
                    >{{
                        t(
                            'Owners can publish through it right away. Members can publish through it only once you allow them. Its posting schedule moves with it, and the person who connected it can still disconnect it.',
                            'Los propietarios pueden publicar a través de ella de inmediato. Los miembros solo cuando tú lo permitas. Su horario de publicación se mueve con ella y quien la conectó aún puede desconectarla.',
                        )
                    }}
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('Keep private', 'Mantener privada') }}</AlertDialogCancel>
                <AlertDialogAction @click="confirm">{{ t('Share', 'Compartir') }}</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
