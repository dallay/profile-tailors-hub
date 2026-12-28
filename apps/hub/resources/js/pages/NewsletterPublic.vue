<script lang="ts" setup>
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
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
    <Head :title="mode === 'subscribe' ? 'Subscribe' : 'Confirm subscription'" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{
                mode === 'subscribe' ? 'Subscribe to ' + (publicationName ?? 'the newsletter') : 'Confirm subscription'
            }}
        </h1>
        <output v-if="feedback">{{ feedback }}</output>
        <p v-else-if="mode === 'subscribe' && !publicationId" class="rounded-lg border p-4 text-sm">
            This publication does not have an active signup form.
        </p>
        <form v-else class="grid gap-4" @submit.prevent="submit">
            <template v-if="mode === 'subscribe'">
                <label class="grid gap-1"
                    >Email<input
                        v-model="form.email"
                        :disabled="form.processing"
                        class="rounded-md border bg-background p-2"
                        maxlength="254"
                        required
                        type="email"
                /></label>
                <p v-if="form.errors.email" class="text-sm text-brand-destructive-text" role="alert">
                    {{ form.errors.email }}
                </p>
                <label class="flex gap-2"
                    ><input v-model="form.consent" :disabled="form.processing" required type="checkbox" />I agree to
                    receive this newsletter.</label
                >
            </template>
            <p v-else>Confirm that you want to receive this newsletter.</p>
            <p v-if="form.hasErrors" role="alert">{{ Object.values(form.errors)[0] }}</p>
            <Button :disabled="form.processing" class="w-fit" type="submit"
                >{{ mode === 'subscribe' ? 'Subscribe' : 'Confirm' }}
            </Button>
        </form>
    </main>
</template>
