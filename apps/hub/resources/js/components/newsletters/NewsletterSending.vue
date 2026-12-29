<script setup lang="ts">
import { computed, ref, toRefs, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Form } from '@inertiajs/vue3';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const { t: tr } = useI18n();
const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { resendAccount, sender, domains, activePublication } = toRefs(workspace.props);
const verifiedDomains = computed(() => domains.value.filter((domain) => domain.status === 'verified'));
const canRotateResendKey = computed(
    () => resendAccount.value.domainCount === 0 && !resendAccount.value.hasSenderOverride,
);
const senderSaved = ref(false);
const useGlobalSender = ref(sender.value === null);
const senderName = ref(sender.value?.fromName ?? '');
const senderEmail = ref(sender.value?.fromEmail ?? '');
const senderDomainId = ref(String(sender.value?.domainId ?? ''));

function resetSender() {
    useGlobalSender.value = sender.value === null;
    senderName.value = sender.value?.fromName ?? '';
    senderEmail.value = sender.value?.fromEmail ?? '';
    senderDomainId.value = String(sender.value?.domainId ?? '');
    senderSaved.value = false;
}
watch(activePublication, resetSender);
watch(sender, resetSender);

const confirmDeleteKey = ref(false);

function deleteResendKey() {
    if (busy.value) return;
    postAction(path + '/providers/resend/delete', 'sending', {
        onFinish: () => {
            confirmDeleteKey.value = false;
        },
    });
}
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">{{ t('Sending settings', 'Ajustes de envío') }}</h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'Add your own Resend key to send from this workspace, or use the platform default email provider.',
                    'Añade tu propia clave de Resend para enviar desde este espacio o usa el proveedor de correo predeterminado de la plataforma.',
                )
            }}
        </p>
    </header>
    <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Resend workspace key', 'Clave Resend del espacio') }}</CardTitle>
                    <CardDescription>{{
                        t(
                            'The key is encrypted at rest and never sent to the browser.',
                            'La clave se cifra en el servidor y nunca se envía al navegador.',
                        )
                    }}</CardDescription>
                </CardHeader>
                <CardContent class="grid gap-4">
                    <p v-if="resendAccount.configured" class="text-sm">
                        {{ t('Resend key on file: ending in ', 'Clave Resend guardada: termina en ') }}
                        <span class="font-mono">{{ resendAccount.keyLastFour }}</span>
                    </p>
                    <p v-else class="text-sm text-muted-foreground">
                        {{
                            t(
                                'Not configured. Emails will be sent using the platform default email provider.',
                                'Sin configurar. Los correos se enviarán con el proveedor de correo predeterminado de la plataforma.',
                            )
                        }}
                    </p>
                    <p
                        v-if="resendAccount.domainCount || resendAccount.hasSenderOverride"
                        class="text-sm text-muted-foreground"
                    >
                        {{
                            t(
                                'Remove workspace domains and sender overrides before rotating or removing this key.',
                                'Elimina los dominios y remitentes propios antes de cambiar o quitar esta clave.',
                            )
                        }}
                    </p>
                    <Form
                        v-if="isOwner"
                        :action="mutationUrl(path + '/providers/resend', 'sending')"
                        method="post"
                        aria-labelledby="resend-key-title"
                        class="grid gap-3"
                        v-slot="{ errors, processing }"
                    >
                        <Field :data-invalid="errors.api_key ? 'true' : undefined">
                            <FieldLabel
                                id="resend-api-key-label"
                                for="resend-api-key"
                                :text="t('Resend API key', 'Clave API de Resend')"
                            />
                            <Input
                                id="resend-api-key"
                                aria-labelledby="resend-api-key-label"
                                name="api_key"
                                type="password"
                                autocomplete="new-password"
                                required
                                maxlength="512"
                                :disabled="processing || (resendAccount.configured && !canRotateResendKey)"
                                :aria-invalid="Boolean(errors.api_key)"
                            />
                            <FieldError v-if="errors.api_key" :errors="[errors.api_key]" />
                        </Field>
                        <p v-if="errors.newsletter" role="alert" class="text-sm text-destructive">
                            {{ errors.newsletter }}
                        </p>
                        <Button
                            type="submit"
                            :disabled="processing || (resendAccount.configured && !canRotateResendKey)"
                        >
                            {{
                                resendAccount.configured
                                    ? t('Replace Resend key', 'Reemplazar clave Resend')
                                    : t('Save Resend key', 'Guardar clave Resend')
                            }}
                        </Button>
                    </Form>
                    <Button
                        v-if="isOwner && resendAccount.configured"
                        type="button"
                        variant="outline"
                        :disabled="busy || !canRotateResendKey"
                        @click="confirmDeleteKey = true"
                    >
                        {{ t('Remove Resend key', 'Quitar clave Resend') }}
                    </Button>
                </CardContent>
            </Card>
        </article>
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Publication sender', 'Remitente de la publicación') }}</CardTitle>
                    <CardDescription>{{
                        t(
                            'A custom From address must use a verified workspace domain.',
                            'Un remitente propio debe usar un dominio verificado del espacio.',
                        )
                    }}</CardDescription>
                </CardHeader>
                <CardContent class="grid gap-4">
                    <p v-if="sender" class="text-sm">
                        {{ sender.fromName }} &lt;{{ sender.fromEmail }}&gt; · {{ sender.domainName }}
                    </p>
                    <p v-else class="text-sm text-muted-foreground">
                        {{
                            t(
                                'This publication uses the global From name and address.',
                                'Esta publicación usa el nombre y dirección From globales.',
                            )
                        }}
                    </p>
                    <Form
                        v-if="isOwner"
                        :action="mutationUrl(path + `/publications/${activePublication.id}/sender`, 'sending')"
                        method="post"
                        aria-labelledby="publication-sender-title"
                        class="grid gap-4"
                        v-slot="{ errors, processing }"
                        @success="senderSaved = true"
                    >
                        <input type="hidden" name="use_global" :value="useGlobalSender ? 'true' : 'false'" />
                        <Field orientation="horizontal">
                            <Switch id="sender-use-global" v-model="useGlobalSender" :disabled="processing" />
                            <FieldLabel
                                for="sender-use-global"
                                :text="t('Use global sender', 'Usar remitente global')"
                            />
                            <FieldDescription>{{
                                t(
                                    'Uses the platform default sender name and email address.',
                                    'Usa el nombre y correo del remitente predeterminado de la plataforma.',
                                )
                            }}</FieldDescription>
                        </Field>
                        <template v-if="!useGlobalSender">
                            <Field :data-invalid="errors.from_name ? 'true' : undefined">
                                <FieldLabel
                                    id="sender-name-label"
                                    for="sender-name"
                                    :text="t('From name', 'Nombre del remitente')"
                                />
                                <Input
                                    id="sender-name"
                                    aria-labelledby="sender-name-label"
                                    v-model="senderName"
                                    name="from_name"
                                    required
                                    maxlength="120"
                                    :disabled="processing"
                                    :aria-invalid="Boolean(errors.from_name)"
                                />
                                <FieldError v-if="errors.from_name" :errors="[errors.from_name]" />
                            </Field>
                            <Field :data-invalid="errors.from_email ? 'true' : undefined">
                                <FieldLabel
                                    id="sender-email-label"
                                    for="sender-email"
                                    :text="t('From email', 'Correo del remitente')"
                                />
                                <Input
                                    id="sender-email"
                                    aria-labelledby="sender-email-label"
                                    v-model="senderEmail"
                                    name="from_email"
                                    type="email"
                                    required
                                    maxlength="254"
                                    :disabled="processing"
                                    :aria-invalid="Boolean(errors.from_email)"
                                />
                                <FieldError v-if="errors.from_email" :errors="[errors.from_email]" />
                            </Field>
                            <Field :data-invalid="errors.domain_id ? 'true' : undefined">
                                <FieldLabel
                                    id="sender-domain-label"
                                    for="sender-domain"
                                    :text="t('Verified domain', 'Dominio verificado')"
                                />
                                <select
                                    id="sender-domain"
                                    aria-labelledby="sender-domain-label"
                                    v-model="senderDomainId"
                                    name="domain_id"
                                    required
                                    :disabled="processing || !verifiedDomains.length"
                                    class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                                >
                                    <option value="">
                                        {{ t('Select a verified domain', 'Selecciona un dominio verificado') }}
                                    </option>
                                    <option
                                        v-for="domain in verifiedDomains"
                                        :key="domain.id"
                                        :value="String(domain.id)"
                                    >
                                        {{ domain.name }}
                                    </option>
                                </select>
                                <FieldError v-if="errors.domain_id" :errors="[errors.domain_id]" />
                            </Field>
                            <p v-if="!verifiedDomains.length" class="text-sm text-muted-foreground">
                                {{
                                    t(
                                        'Verify a Resend domain before using a custom sender.',
                                        'Verifica un dominio Resend antes de usar un remitente propio.',
                                    )
                                }}
                            </p>
                        </template>
                        <p v-if="errors.newsletter" role="alert" class="text-sm text-destructive">
                            {{ errors.newsletter }}
                        </p>
                        <Button type="submit" :disabled="processing || (!useGlobalSender && !verifiedDomains.length)">{{
                            t('Save sender', 'Guardar remitente')
                        }}</Button>
                        <output v-if="senderSaved" class="text-sm text-muted-foreground">{{
                            t('Sender settings saved.', 'Remitente guardado.')
                        }}</output>
                    </Form>
                </CardContent>
            </Card>
        </article>
    </div>
    <ConfirmActionDialog
        v-model:open="confirmDeleteKey"
        :busy="busy"
        :confirm-label="tr('common.confirm.newsletters.deleteResendKeyConfirm')"
        :description="tr('common.confirm.newsletters.deleteResendKeyDescription')"
        :title="tr('common.confirm.newsletters.deleteResendKeyTitle')"
        confirm-variant="destructive"
        @confirm="deleteResendKey"
    />
</template>
