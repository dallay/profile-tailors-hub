<script setup lang="ts">
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { escapeHeadText } from '@/lib/head-text';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
import { t } from '@/lib/locale';
const props = defineProps<{
    mode: 'subscribe' | 'confirm';
    value: string;
    csrfToken: string;
    publicationId?: string | null;
    publicationName?: string | null;
    referralCode?: string | null;
}>();
const page = usePage();
const form = useForm({ email: '', consent: false });
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    if (flash?.code === 'subscription_requested')
        return t(
            'If this address can subscribe, a confirmation email will be sent.',
            'Si esta dirección puede suscribirse, recibirá un correo de confirmación.',
        );
    if (flash?.code === 'subscription_confirmed')
        return t('Your subscription is confirmed.', 'Tu suscripción está confirmada.');
    return undefined;
});

function submit() {
    const url = '/newsletters/' + props.mode + '/' + encodeURIComponent(props.value);
    const query = new URLSearchParams();
    if (props.mode === 'subscribe' && props.publicationId) query.set('publicationId', String(props.publicationId));
    if (props.mode === 'subscribe' && props.referralCode) query.set('ref', props.referralCode);
    const parameters = query.toString();
    const suffix = parameters ? `?${parameters}` : '';
    form.post(url + suffix, {
        headers: { 'X-CSRF-TOKEN': props.csrfToken },
        onSuccess: () => form.reset(),
    });
}
</script>
<template>
    <Head>
        <title>
            {{
                escapeHeadText(
                    mode === 'subscribe'
                        ? t('Subscribe', 'Suscribirse')
                        : t('Confirm subscription', 'Confirmar suscripción'),
                )
            }}
        </title>
    </Head>
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{
                mode === 'subscribe'
                    ? t('Subscribe to ', 'Suscribirse a ') + (publicationName ?? t('the newsletter', 'el boletín'))
                    : t('Confirm subscription', 'Confirmar suscripción')
            }}
        </h1>
        <output v-if="feedback">{{ feedback }}</output>
        <p v-else-if="mode === 'subscribe' && !publicationId" class="rounded-lg border p-4 text-sm">
            {{
                t(
                    'This publication does not have an active signup form.',
                    'Esta publicación no tiene un formulario de suscripción activo.',
                )
            }}
        </p>
        <form v-else class="grid gap-4" @submit.prevent="submit">
            <template v-if="mode === 'subscribe'">
                <label class="grid gap-1"
                    >{{ t('Email', 'Correo electrónico')
                    }}<input
                        v-model="form.email"
                        type="email"
                        required
                        maxlength="254"
                        :disabled="form.processing"
                        class="rounded-md border bg-background p-2"
                /></label>
                <p v-if="form.errors.email" role="alert" class="text-sm text-brand-destructive-text">
                    {{ form.errors.email }}
                </p>
                <label class="flex gap-2"
                    ><input v-model="form.consent" type="checkbox" required :disabled="form.processing" />{{
                        t('I agree to receive this newsletter.', 'Acepto recibir este boletín.')
                    }}</label
                >
            </template>
            <p v-else>
                {{
                    t('Confirm that you want to receive this newsletter.', 'Confirma que quieres recibir este boletín.')
                }}
            </p>
            <p v-if="form.hasErrors" role="alert">{{ Object.values(form.errors)[0] }}</p>
            <Button class="w-fit" :disabled="form.processing" type="submit">{{
                mode === 'subscribe' ? t('Subscribe', 'Suscribirse') : t('Confirm', 'Confirmar')
            }}</Button>
        </form>
    </main>
</template>
