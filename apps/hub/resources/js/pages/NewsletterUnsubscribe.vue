<script setup lang="ts">
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { escapeHeadText } from '@/lib/head-text';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
const { t } = useI18n();
const props = defineProps<{ token: string | null; csrfToken: string; expired: boolean }>();
const page = usePage();
const form = useForm({});
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    return flash?.code === 'unsubscribed' ? t('newsletters.unsubscribe.feedback') : undefined;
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
        <title>{{ escapeHeadText(t('newsletters.unsubscribe.title')) }}</title>
    </Head>
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{ t('newsletters.unsubscribe.heading') }}
        </h1>
        <output v-if="feedback">{{ feedback }}</output>
        <p v-else-if="expired">
            {{ t('newsletters.unsubscribe.expired') }}
        </p>
        <p v-else-if="!token">
            {{ t('newsletters.unsubscribe.unavailable') }}
        </p>
        <template v-else>
            <p>
                {{ t('newsletters.unsubscribe.confirmDescription') }}
            </p>
            <p v-if="form.hasErrors" role="alert">
                {{ t('newsletters.unsubscribe.invalidLink') }}
            </p>
            <form @submit.prevent="unsubscribe">
                <Button class="w-fit" :disabled="form.processing" type="submit">{{
                    t('newsletters.unsubscribe.title')
                }}</Button>
            </form>
        </template>
    </main>
</template>
