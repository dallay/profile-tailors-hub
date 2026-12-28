<script lang="ts" setup>
import { computed, ref, toRefs, watch } from 'vue';
import { Form } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { busy, isOwner, path, mutationUrl, postAction } = workspace;
const { resendAccount, mailDriver, sender, domains, activePublication } = toRefs(workspace.props);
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

function deleteResendKey() {
    postAction(path + '/providers/resend/delete', 'sending');
}
</script>

<template>
    <header class="grid gap-1">
        <h2 class="text-lg font-semibold">{{ t('Sending settings', 'Ajustes de envío') }}</h2>
        <p class="text-sm text-muted-foreground">
            {{
                t(
                    'A workspace Resend key uses BYOK; otherwise email uses the app mailer.',
                    'Una clave Resend del espacio usa BYOK; sin ella, el correo usa el proveedor global.',
                )
            }}
        </p>
    </header>
    <div class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
        <article>
            <Card>
                <CardHeader>
                    <CardTitle>{{ t('Resend workspace key', 'Clave Resend del espacio') }}</CardTitle>
                    <CardDescription
                        >{{
                            t(
                                'The key is encrypted at rest and never sent to the browser.',
                                'La clave se cifra en el servidor y nunca se envía al navegador.',
                            )
                        }}
                    </CardDescription>
                </CardHeader>
                <CardContent class="grid gap-4">
                    <p v-if="resendAccount.configured" class="text-sm">
                        {{ t('Resend key on file: ending in ', 'Clave Resend guardada: termina en ') }}
                        <span class="font-mono">{{ resendAccount.keyLastFour }}</span>
                    </p>
                    <p v-else class="text-sm text-muted-foreground">
                        {{ t('Not configured. The global ', 'Sin configurar. El proveedor global ')
                        }}<span class="font-medium">{{ mailDriver }}</span
                        >{{ t(' mailer will be used.', ' será el proveedor de envío.') }}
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
                        v-slot="{ errors, processing }"
                        :action="mutationUrl(path + '/providers/resend', 'sending')"
                        aria-labelledby="resend-key-title"
                        class="grid gap-3"
                        method="post"
                    >
                        <Field :data-invalid="errors.api_key ? 'true' : undefined">
                            <FieldLabel
                                id="resend-api-key-label"
                                :text="t('Resend API key', 'Clave API de Resend')"
                                for="resend-api-key"
                            />
                            <Input
                                id="resend-api-key"
                                :aria-invalid="Boolean(errors.api_key)"
                                :disabled="processing || (resendAccount.configured && !canRotateResendKey)"
                                aria-labelledby="resend-api-key-label"
                                autocomplete="new-password"
                                maxlength="512"
                                name="api_key"
                                required
                                type="password"
                            />
                            <FieldError v-if="errors.api_key" :errors="[errors.api_key]" />
                        </Field>
                        <p v-if="errors.newsletter" class="text-sm text-brand-destructive-text" role="alert">
                            {{ errors.newsletter }}
                        </p>
                        <Button
                            :disabled="processing || (resendAccount.configured && !canRotateResendKey)"
                            type="submit"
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
                        :disabled="busy || !canRotateResendKey"
                        type="button"
                        variant="outline"
                        @click="deleteResendKey"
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
                    <CardDescription
                        >{{
                            t(
                                'A custom From address must use a verified workspace domain.',
                                'Un remitente propio debe usar un dominio verificado del espacio.',
                            )
                        }}
                    </CardDescription>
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
                        v-slot="{ errors, processing }"
                        :action="mutationUrl(path + `/publications/${activePublication.id}/sender`, 'sending')"
                        aria-labelledby="publication-sender-title"
                        class="grid gap-4"
                        method="post"
                        @success="senderSaved = true"
                    >
                        <input :value="useGlobalSender ? 'true' : 'false'" name="use_global" type="hidden" />
                        <Field orientation="horizontal">
                            <Switch id="sender-use-global" v-model="useGlobalSender" :disabled="processing" />
                            <FieldLabel
                                :text="t('Use global sender', 'Usar remitente global')"
                                for="sender-use-global"
                            />
                            <FieldDescription
                                >{{
                                    t(
                                        'Uses MAIL_FROM_NAME and MAIL_FROM_ADDRESS.',
                                        'Usa MAIL_FROM_NAME y MAIL_FROM_ADDRESS.',
                                    )
                                }}
                            </FieldDescription>
                        </Field>
                        <template v-if="!useGlobalSender">
                            <Field :data-invalid="errors.from_name ? 'true' : undefined">
                                <FieldLabel
                                    id="sender-name-label"
                                    :text="t('From name', 'Nombre del remitente')"
                                    for="sender-name"
                                />
                                <Input
                                    id="sender-name"
                                    v-model="senderName"
                                    :aria-invalid="Boolean(errors.from_name)"
                                    :disabled="processing"
                                    aria-labelledby="sender-name-label"
                                    maxlength="120"
                                    name="from_name"
                                    required
                                />
                                <FieldError v-if="errors.from_name" :errors="[errors.from_name]" />
                            </Field>
                            <Field :data-invalid="errors.from_email ? 'true' : undefined">
                                <FieldLabel
                                    id="sender-email-label"
                                    :text="t('From email', 'Correo del remitente')"
                                    for="sender-email"
                                />
                                <Input
                                    id="sender-email"
                                    v-model="senderEmail"
                                    :aria-invalid="Boolean(errors.from_email)"
                                    :disabled="processing"
                                    aria-labelledby="sender-email-label"
                                    maxlength="254"
                                    name="from_email"
                                    required
                                    type="email"
                                />
                                <FieldError v-if="errors.from_email" :errors="[errors.from_email]" />
                            </Field>
                            <Field :data-invalid="errors.domain_id ? 'true' : undefined">
                                <FieldLabel
                                    id="sender-domain-label"
                                    :text="t('Verified domain', 'Dominio verificado')"
                                    for="sender-domain"
                                />
                                <select
                                    id="sender-domain"
                                    v-model="senderDomainId"
                                    :disabled="processing || !verifiedDomains.length"
                                    aria-labelledby="sender-domain-label"
                                    class="border-input bg-background text-foreground h-8 rounded-lg border px-2.5 text-sm"
                                    name="domain_id"
                                    required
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
                        <p v-if="errors.newsletter" class="text-sm text-brand-destructive-text" role="alert">
                            {{ errors.newsletter }}
                        </p>
                        <Button :disabled="processing || (!useGlobalSender && !verifiedDomains.length)" type="submit"
                            >{{ t('Save sender', 'Guardar remitente') }}
                        </Button>
                        <output v-if="senderSaved" class="text-sm text-muted-foreground"
                            >{{ t('Sender settings saved.', 'Remitente guardado.') }}
                        </output>
                    </Form>
                </CardContent>
            </Card>
        </article>
    </div>
</template>
