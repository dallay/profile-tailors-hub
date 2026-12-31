<script lang="ts" setup>
import { ref, toRefs } from 'vue';
import { useI18n } from 'vue-i18n';
import { Form } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { type NewsletterDomain, useNewsletterWorkspace } from './workspace';

const { t: tr } = useI18n();
const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { resendAccount, domains } = toRefs(workspace.props);
const domainDialog = ref(false);
const domainName = ref('');
const domainRegion = ref('us-east-1');
const pendingDelete = ref<NewsletterDomain | null>(null);

function domainAction(domain: NewsletterDomain, action: 'verify' | 'refresh') {
    postAction(path + `/domains/${domain.id}/${action}`, 'domains');
}

function confirmDeleteDomain() {
    const domain = pendingDelete.value;
    if (!domain || busy.value) return;
    postAction(path + `/domains/${domain.id}/delete`, 'domains', {
        onFinish: () => {
            pendingDelete.value = null;
        },
    });
}

function domainStatusLabel(status: string) {
    if (status === 'verified') return tr('newsletters.domains.verified');
    if (status === 'pending') return tr('newsletters.domains.pendingVerification');
    return tr('newsletters.domains.needsAttention', { status: status.replaceAll('_', ' ') });
}
</script>

<template>
    <header class="flex flex-wrap items-center justify-between gap-3">
        <div>
            <h2 class="text-lg font-semibold">{{ tr('newsletters.domains.title') }}</h2>
            <p class="text-sm text-muted-foreground">
                {{ tr('newsletters.domains.description') }}
            </p>
        </div>
        <Button v-if="isOwner && resendAccount.configured" type="button" @click="domainDialog = true"
            >{{ tr('newsletters.domains.add') }}
        </Button>
    </header>
    <p v-if="!resendAccount.configured" class="rounded-lg border p-4 text-sm text-muted-foreground">
        {{ tr('newsletters.domains.configureKey') }}
    </p>
    <Empty v-else-if="!domains.length">
        <EmptyHeader>
            <EmptyTitle>{{ tr('newsletters.domains.emptyTitle') }}</EmptyTitle>
            <EmptyDescription>{{ tr('newsletters.domains.emptyDescription') }} </EmptyDescription>
        </EmptyHeader>
    </Empty>
    <div v-else class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article v-for="domain in domains" :key="domain.id">
            <Card>
                <CardHeader>
                    <CardTitle>{{ domain.name }}</CardTitle>
                    <CardDescription>{{ domain.region }}</CardDescription>
                </CardHeader>
                <CardContent class="grid gap-3">
                    <Badge :variant="domain.status === 'verified' ? 'secondary' : 'outline'"
                        >{{ domainStatusLabel(domain.status) }}
                    </Badge>
                    <ul v-if="domain.records.length" class="grid gap-2">
                        <li
                            v-for="record in domain.records"
                            :key="`${record.recordType}-${record.name}-${record.value}`"
                            class="grid gap-1 rounded-md border p-3 text-sm"
                        >
                            <span class="font-medium"
                                >{{ record.record }} · {{ record.recordType }} · {{ record.name }}</span
                            >
                            <code class="break-all">{{ record.value }}</code>
                            <span class="text-muted-foreground"
                                >{{ record.status }} · TTL {{ record.ttl ?? tr('newsletters.domains.auto') }}</span
                            >
                        </li>
                    </ul>
                    <p v-else class="text-sm text-muted-foreground">
                        {{ tr('newsletters.domains.noRecords') }}
                    </p>
                    <p v-if="domain.inUse" class="text-sm text-muted-foreground">
                        {{ tr('newsletters.domains.inUse') }}
                    </p>
                </CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button
                        v-if="isOwner && domain.status !== 'verified'"
                        :disabled="busy"
                        size="sm"
                        type="button"
                        @click="domainAction(domain, 'verify')"
                        >{{ tr('newsletters.domains.verify') }}
                    </Button>
                    <Button
                        v-if="isOwner"
                        :disabled="busy"
                        size="sm"
                        type="button"
                        variant="outline"
                        @click="domainAction(domain, 'refresh')"
                        >{{ tr('newsletters.domains.refresh') }}
                    </Button>
                    <Button
                        v-if="isOwner"
                        :disabled="busy || domain.inUse"
                        size="sm"
                        type="button"
                        variant="ghost"
                        @click="pendingDelete = domain"
                        >{{ tr('newsletters.domains.delete') }}
                    </Button>
                </CardFooter>
            </Card>
        </article>
    </div>
    <Dialog v-model:open="domainDialog">
        <DialogContent>
            <DialogHeader>
                <DialogTitle id="newsletter-domain-title">{{ tr('newsletters.domains.addTitle') }} </DialogTitle>
                <DialogDescription>{{ tr('newsletters.domains.addDescription') }} </DialogDescription>
            </DialogHeader>
            <Form
                v-slot="{ errors, processing }"
                :action="mutationUrl(path + '/domains', 'domains')"
                aria-labelledby="newsletter-domain-title"
                class="grid gap-4"
                method="post"
                @success="
                    domainDialog = false;
                    domainName = '';
                "
            >
                <Field :data-invalid="errors.name ? 'true' : undefined">
                    <FieldLabel
                        id="newsletter-domain-name-label"
                        :text="tr('newsletters.domains.name')"
                        for="newsletter-domain-name"
                    />
                    <Input
                        id="newsletter-domain-name"
                        v-model="domainName"
                        :aria-invalid="Boolean(errors.name)"
                        :disabled="processing"
                        aria-labelledby="newsletter-domain-name-label"
                        maxlength="253"
                        name="name"
                        required
                    />
                    <FieldError v-if="errors.name" :errors="[errors.name]" />
                </Field>
                <Field :data-invalid="errors.region ? 'true' : undefined">
                    <FieldLabel
                        id="newsletter-domain-region-label"
                        :text="tr('newsletters.domains.region')"
                        for="newsletter-domain-region"
                    />
                    <NativeSelect
                        id="newsletter-domain-region"
                        v-model="domainRegion"
                        :aria-invalid="Boolean(errors.region)"
                        :disabled="processing"
                        aria-labelledby="newsletter-domain-region-label"
                        name="region"
                        required
                    >
                        <NativeSelectOption value="us-east-1">{{
                            tr('newsletters.domains.regions.usEast')
                        }}</NativeSelectOption>
                        <NativeSelectOption value="eu-west-1">{{
                            tr('newsletters.domains.regions.euWest')
                        }}</NativeSelectOption>
                        <NativeSelectOption value="sa-east-1">{{
                            tr('newsletters.domains.regions.southAmericaEast')
                        }}</NativeSelectOption>
                        <NativeSelectOption value="ap-northeast-1">
                            {{ tr('newsletters.domains.regions.asiaPacificNortheast') }}
                        </NativeSelectOption>
                    </NativeSelect>
                    <FieldError v-if="errors.region" :errors="[errors.region]" />
                </Field>
                <p v-if="errors.newsletter" class="text-sm text-destructive" role="alert">
                    {{ errors.newsletter }}
                </p>
                <Button :disabled="processing" type="submit">{{ tr('newsletters.domains.add') }}</Button>
            </Form>
        </DialogContent>
    </Dialog>
    <ConfirmActionDialog
        :busy="busy"
        :confirm-label="tr('common.confirm.newsletters.deleteDomainConfirm')"
        :description="tr('common.confirm.newsletters.deleteDomainDescription')"
        :open="Boolean(pendingDelete)"
        :title="pendingDelete ? tr('common.confirm.newsletters.deleteDomainTitle', { name: pendingDelete.name }) : ''"
        confirm-variant="destructive"
        @cancel="pendingDelete = null"
        @confirm="confirmDeleteDomain"
        @update:open="(value) => !value && (pendingDelete = null)"
    />
</template>
