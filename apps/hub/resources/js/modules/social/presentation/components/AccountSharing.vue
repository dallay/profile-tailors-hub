<script lang="ts" setup>
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Switch } from '@/components/ui/switch';
import ChannelAvatar from '@/modules/social/presentation/components/ChannelAvatar.vue';
import SettingsSection from '@/modules/social/presentation/components/SettingsSection.vue';
import { useProfileRefresh } from '@/modules/social/application/useProfileRefresh';
import {
    accountName,
    type ChannelAccount,
    type Message,
    membersRule,
    shareFailure,
    type ShareRequest,
    shareStatusText,
    switchNotice,
    waitingFor,
} from '@/modules/social/domain/account-shares';
import type { PublishingChannelKey } from '@/modules/social/domain/composer';
import { post, RequestError } from '@/lib/workspace-requests';

const props = defineProps<{
    accounts: ChannelAccount[];
    requests: ShareRequest[];
    workspaceId: string;
    csrf: string;
    owner: boolean;
}>();
const { t, locale } = useI18n();
const base = computed(() => `/w/${props.workspaceId}/publishing`);
const busy = ref(false);
const error = ref('');
const notice = ref('');
/** What the open confirmation would share: the reader's own account, or a member's request. */
const confirming = ref<{
    title: string;
    description: string;
    confirmLabel: string;
    cancelLabel: string;
    destructive?: boolean;
    run: () => Promise<void>;
}>();

const reportPicture = useProfileRefresh(
    () => props.workspaceId,
    () => props.csrf,
);

const own = computed(() => props.accounts.filter((account) => account.mine));
const shared = computed(() => props.accounts.filter((account) => account.visibility === 'workspace'));
const others = computed(() => props.requests.filter((request) => !request.mine));
const mine = computed(() => props.requests.filter((request) => request.mine));
const waiting = computed(() => others.value.filter((request) => request.status === 'pending'));
const nowShared: Message = { key: 'social.accountSharing.notice.shared' };

/** The network an account belongs to; anything not Threads is drawn as LinkedIn. */
function channelKey(provider: string): PublishingChannelKey {
    return provider === 'threads' ? 'threads' : 'linkedin';
}

function say(message: Message) {
    return t(message.key, message.params ?? {});
}

function date(seconds: number) {
    return new Date(seconds * 1000).toLocaleDateString(locale.value, { dateStyle: 'medium' });
}

function reload() {
    // Sharing moves a posting schedule between people, so the schedule shown reloads with it.
    router.reload({ only: ['accounts', 'accountShares', 'channels', 'schedule', 'upcomingSlots', 'heldSlots'] });
}

/** Runs one action at a time; a failure says why, and a conflict reloads what changed. */
async function run(action: () => Promise<void>, done: Message, conflict?: Message) {
    if (busy.value) return;
    busy.value = true;
    error.value = '';
    notice.value = '';
    try {
        await action();
        notice.value = say(done);
        reload();
    } catch (error_) {
        const status = error_ instanceof RequestError ? error_.status : 0;
        error.value = say(status === 409 && conflict ? conflict : shareFailure(status));
        if (status === 409 || status === 404) reload();
    } finally {
        busy.value = false;
    }
}

function share(account: ChannelAccount) {
    const send = () => post(`${base.value}/accounts/${account.id}/shares`, {}, props.csrf).then(() => undefined);
    if (!props.owner) return run(send, { key: 'social.accountSharing.notice.requestSent' });
    ask(say(accountName(account)), () => run(send, nowShared));
}

function ask(name: string, action: () => Promise<void>) {
    confirming.value = {
        title: t('social.accountSharing.confirm.title', { name }),
        description: t('social.accountSharing.confirm.description'),
        confirmLabel: t('social.accountSharing.confirm.share'),
        cancelLabel: t('social.accountSharing.confirm.keepPrivate'),
        run: action,
    };
}

/** Makes a shared account private to its connector again, once the reader confirms what that
 * cancels. The connector or an owner may; the server decides. */
function stopSharing(account: ChannelAccount) {
    const send = () => post(`${base.value}/accounts/${account.id}/shares/delete`, {}, props.csrf).then(() => undefined);
    confirming.value = {
        title: t('social.accountSharing.stop.title', { name: say(accountName(account)) }),
        description: t('social.accountSharing.stop.description'),
        confirmLabel: t('social.accountSharing.stop.confirm'),
        cancelLabel: t('social.accountSharing.stop.keep'),
        destructive: true,
        run: () =>
            run(
                send,
                { key: 'social.accountSharing.notice.unshared' },
                { key: 'social.accountSharing.failure.unshareConflict' },
            ),
    };
}

function approve(request: ShareRequest) {
    ask(say(accountName(request)), () =>
        run(
            () =>
                post(`${base.value}/account-shares/${request.id}`, { approve: true }, props.csrf).then(() => undefined),
            nowShared,
        ),
    );
}

const reject = (request: ShareRequest) =>
    run(
        () => post(`${base.value}/account-shares/${request.id}`, { approve: false }, props.csrf).then(() => undefined),
        { key: 'social.accountSharing.notice.rejected' },
    );

const withdraw = (request: ShareRequest) =>
    run(() => post(`${base.value}/account-shares/${request.id}/delete`, {}, props.csrf).then(() => undefined), {
        key: 'social.accountSharing.notice.withdrawn',
    });

/** Sets who may publish through a shared account. The request names the value, not a toggle, so a
 * page left open while another owner changed it never flips it the wrong way. */
const allowMembers = (account: ChannelAccount, membersCanPublish: boolean) =>
    run(
        () =>
            post(`${base.value}/accounts/${account.id}`, { members_can_publish: membersCanPublish }, props.csrf).then(
                () => undefined,
            ),
        switchNotice(membersCanPublish, say(accountName(account))),
    );

async function confirm() {
    const action = confirming.value?.run;
    if (!action || busy.value) return;
    try {
        await action();
    } finally {
        confirming.value = undefined;
    }
}
</script>

<template>
    <SettingsSection
        :description="
            owner ? t('social.accountSharing.description.owner') : t('social.accountSharing.description.member')
        "
        :title="t('social.accountSharing.title')"
        title-id="account-sharing-title"
    >
        <div :aria-busy="busy" class="grid gap-8">
            <section aria-labelledby="own-accounts-title" class="grid gap-3">
                <h3 id="own-accounts-title" class="text-sm font-medium">
                    {{ t('social.accountSharing.yourAccounts') }}
                </h3>
                <p v-if="!own.length" class="text-sm text-muted-foreground">
                    {{ t('social.accountSharing.noOwnAccounts') }}
                </p>
                <ItemGroup v-else :aria-label="t('social.accountSharing.yourAccounts')">
                    <Item v-for="account in own" :key="account.id" role="listitem" size="sm" variant="outline">
                        <ItemMedia>
                            <ChannelAvatar
                                :avatar-url="account.avatarUrl"
                                @failed="reportPicture(account.id)"
                                :name="say(accountName(account))"
                                :network="channelKey(account.provider)"
                                size="sm"
                            />
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>{{ say(accountName(account)) }}</ItemTitle>
                            <ItemDescription class="flex flex-wrap items-center gap-2">
                                <Badge :variant="account.visibility === 'workspace' ? 'secondary' : 'outline'"
                                    >{{
                                        account.visibility === 'workspace'
                                            ? t('social.accountSharing.sharedWithWorkspace')
                                            : t('social.accountSharing.privateToYou')
                                    }}
                                </Badge>
                                <Badge v-if="waitingFor(account, requests)" variant="secondary"
                                    >{{ say(shareStatusText('pending')) }}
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
                                >{{ t('social.accountSharing.withdrawRequest') }}
                            </Button>
                            <Button
                                v-else-if="account.canShare"
                                :disabled="busy"
                                size="sm"
                                variant="outline"
                                @click="share(account)"
                                >{{
                                    owner
                                        ? t('social.accountSharing.shareWithWorkspace')
                                        : t('social.accountSharing.askOwnerToShare')
                                }}
                            </Button>
                        </ItemActions>
                    </Item>
                </ItemGroup>
            </section>

            <section aria-labelledby="shared-accounts-title" class="grid gap-3">
                <h3 id="shared-accounts-title" class="text-sm font-medium">
                    {{ t('social.accountSharing.sharedAccounts') }}
                </h3>
                <p v-if="!shared.length" class="text-sm text-muted-foreground">
                    {{ t('social.accountSharing.noSharedAccounts') }}
                </p>
                <ItemGroup v-else :aria-label="t('social.accountSharing.sharedAccounts')">
                    <Item v-for="account in shared" :key="account.id" role="listitem" size="sm" variant="outline">
                        <ItemMedia>
                            <ChannelAvatar
                                :avatar-url="account.avatarUrl"
                                @failed="reportPicture(account.id)"
                                :name="say(accountName(account))"
                                :network="channelKey(account.provider)"
                                size="sm"
                            />
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>{{ say(accountName(account)) }}</ItemTitle>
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
                                            t('social.accountSharing.membersCanPublishThrough', {
                                                name: say(accountName(account)),
                                            })
                                        "
                                    />
                                    <FieldDescription :id="`members-can-publish-${account.id}-help`"
                                        >{{ t('social.accountSharing.ownersAlwaysCan') }}
                                    </FieldDescription>
                                </FieldContent>
                            </Field>
                            <ItemDescription v-else>
                                <Badge :variant="account.membersCanPublish ? 'secondary' : 'outline'"
                                    >{{ say(membersRule(account.membersCanPublish)) }}
                                </Badge>
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions v-if="account.canUnshare">
                            <Button :disabled="busy" size="sm" variant="outline" @click="stopSharing(account)">
                                {{ t('social.accountSharing.stop.action') }}
                            </Button>
                        </ItemActions>
                    </Item>
                </ItemGroup>
            </section>

            <section v-if="owner" aria-labelledby="member-requests-title" class="grid gap-3">
                <h3 id="member-requests-title" class="text-sm font-medium">
                    {{ t('social.accountSharing.memberRequests') }}
                </h3>
                <p v-if="!waiting.length" class="text-sm text-muted-foreground">
                    {{ t('social.accountSharing.noRequestsWaiting') }}
                </p>
                <ItemGroup v-if="others.length" :aria-label="t('social.accountSharing.memberRequests')">
                    <Item v-for="request in others" :key="request.id" role="listitem" size="sm" variant="outline">
                        <ItemContent>
                            <ItemTitle>{{ say(accountName(request)) }}</ItemTitle>
                            <ItemDescription class="flex flex-wrap items-center gap-2">
                                <span>{{ request.requester }}</span>
                                <Badge :variant="request.status === 'pending' ? 'secondary' : 'outline'"
                                    >{{ say(shareStatusText(request.status)) }}
                                </Badge>
                                <span>{{ t('social.accountSharing.asked', { date: date(request.requestedAt) }) }}</span>
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions v-if="request.canDecide" class="flex-wrap">
                            <Button :disabled="busy" size="sm" @click="approve(request)"
                                >{{ t('social.accountSharing.approve') }}
                            </Button>
                            <Button :disabled="busy" size="sm" variant="outline" @click="reject(request)"
                                >{{ t('social.accountSharing.reject') }}
                            </Button>
                        </ItemActions>
                    </Item>
                </ItemGroup>
            </section>

            <section v-if="mine.length" aria-labelledby="own-requests-title" class="grid gap-3">
                <h3 id="own-requests-title" class="text-sm font-medium">
                    {{ t('social.accountSharing.yourRequests') }}
                </h3>
                <ItemGroup :aria-label="t('social.accountSharing.yourRequests')">
                    <Item v-for="request in mine" :key="request.id" role="listitem" size="sm" variant="outline">
                        <ItemContent>
                            <ItemTitle>{{ say(accountName(request)) }}</ItemTitle>
                            <ItemDescription class="flex flex-wrap items-center gap-2">
                                <Badge :variant="request.status === 'pending' ? 'secondary' : 'outline'"
                                    >{{ say(shareStatusText(request.status)) }}
                                </Badge>
                                <span>{{ t('social.accountSharing.asked', { date: date(request.requestedAt) }) }}</span>
                                <span v-if="request.decidedAt">{{
                                    t('social.accountSharing.answered', { date: date(request.decidedAt) })
                                }}</span>
                            </ItemDescription>
                        </ItemContent>
                    </Item>
                </ItemGroup>
            </section>

            <p v-if="error" class="text-sm text-destructive" role="alert">{{ error }}</p>
            <output v-else-if="notice" class="block text-sm">{{ notice }}</output>
        </div>
    </SettingsSection>

    <ConfirmActionDialog
        :busy="busy"
        :cancel-label="confirming?.cancelLabel ?? ''"
        :confirm-label="confirming?.confirmLabel ?? ''"
        :description="confirming?.description ?? ''"
        :open="Boolean(confirming)"
        :title="confirming?.title ?? ''"
        :confirm-variant="confirming?.destructive ? 'destructive' : 'default'"
        @cancel="confirming = undefined"
        @confirm="confirm"
        @update:open="(value) => !value && (confirming = undefined)"
    />
</template>
