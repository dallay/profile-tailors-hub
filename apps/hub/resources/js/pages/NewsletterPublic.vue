<script setup lang="ts">
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { escapeHeadText } from '@/lib/head-text';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
const { t } = useI18n();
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
    if (flash?.code === 'subscription_requested') return t('newsletters.public.subscriptionRequested');
    if (flash?.code === 'subscription_confirmed') return t('newsletters.public.subscriptionConfirmed');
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
                        ? t('newsletters.public.subscribe')
                        : t('newsletters.public.confirmSubscription'),
                )
            }}
        </title>
    </Head>
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{
                mode === 'subscribe'
                    ? t('newsletters.public.subscribeTo', {
                          publication: publicationName ?? t('newsletters.public.newsletter'),
                      })
                    : t('newsletters.public.confirmSubscription')
            }}
        </h1>
        <output v-if="feedback">{{ feedback }}</output>
        <p v-else-if="mode === 'subscribe' && !publicationId" class="rounded-lg border p-4 text-sm">
            {{ t('newsletters.public.noForm') }}
        </p>
        <form v-else class="grid gap-4" @submit.prevent="submit">
            <template v-if="mode === 'subscribe'">
                <label class="grid gap-1"
                    >{{ t('newsletters.public.email')
                    }}<input
                        v-model="form.email"
                        type="email"
                        required
                        maxlength="254"
                        :disabled="form.processing"
                        class="rounded-md border bg-background p-2"
                /></label>
                <p v-if="form.errors.email" role="alert" class="text-sm text-destructive">
                    {{ form.errors.email }}
                </p>
                <label class="flex gap-2"
                    ><input v-model="form.consent" type="checkbox" required :disabled="form.processing" />{{
                        t('newsletters.public.consent')
                    }}</label
                >
            </template>
            <p v-else>
                {{ t('newsletters.public.confirmDescription') }}
            </p>
            <p v-if="form.hasErrors" role="alert">{{ Object.values(form.errors)[0] }}</p>
            <Button class="w-fit" :disabled="form.processing" type="submit">{{
                mode === 'subscribe' ? t('newsletters.public.subscribe') : t('newsletters.public.confirm')
            }}</Button>
        </form>
    </main>
</template>
