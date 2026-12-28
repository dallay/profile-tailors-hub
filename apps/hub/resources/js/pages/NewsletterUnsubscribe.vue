<script setup lang="ts">
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { escapeHeadText } from '@/lib/head-text';
import { t } from '@/lib/locale';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
const props = defineProps<{ token: string | null; csrfToken: string; expired: boolean }>();
const page = usePage();
const form = useForm({});
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    return flash?.code === 'unsubscribed'
        ? t('You have been unsubscribed.', 'Te has dado de baja correctamente.')
        : undefined;
});

function unsubscribe() {
    if (!props.token) return;
    form.post('/newsletters/unsubscribe/' + encodeURIComponent(props.token), {
        headers: { 'X-CSRF-TOKEN': props.csrfToken },
    });
}
</script>
<template>
    <Head>
        <title>{{ escapeHeadText(t('Unsubscribe', 'Cancelar suscripción')) }}</title>
    </Head>
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{ t('Unsubscribe from this newsletter', 'Cancelar la suscripción a este boletín') }}
        </h1>
        <output v-if="feedback">{{ feedback }}</output>
        <p v-else-if="expired">
            {{
                t(
                    'This link has expired. Contact the newsletter owner to stop receiving this newsletter.',
                    'Este enlace ha caducado. Ponte en contacto con el propietario del boletín para dejar de recibirlo.',
                )
            }}
        </p>
        <p v-else-if="!token">
            {{
                t(
                    'This confirmation is no longer available. Open the link in your email again, or contact the newsletter owner.',
                    'Esta confirmación ya no está disponible. Vuelve a abrir el enlace en tu correo o ponte en contacto con el propietario del boletín.',
                )
            }}
        </p>
        <template v-else>
            <p>
                {{
                    t(
                        'Confirm that you no longer want to receive this newsletter.',
                        'Confirma que ya no deseas recibir este boletín.',
                    )
                }}
            </p>
            <p v-if="form.hasErrors" role="alert">
                {{
                    t(
                        'The link could not be used. Open the link in your email again, or contact the newsletter owner.',
                        'No se pudo usar el enlace. Vuelve a abrir el enlace en tu correo o ponte en contacto con el propietario del boletín.',
                    )
                }}
            </p>
            <form @submit.prevent="unsubscribe">
                <Button class="w-fit" :disabled="form.processing" type="submit">{{
                    t('Unsubscribe', 'Cancelar suscripción')
                }}</Button>
            </form>
        </template>
    </main>
</template>
