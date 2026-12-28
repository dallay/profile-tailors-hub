<script lang="ts" setup>
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { readNewsletterFlash } from '@/lib/newsletter-flash';

const props = defineProps<{ token: string | null; csrfToken: string; expired: boolean }>();
const page = usePage();
const form = useForm({});
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    return flash?.code === 'unsubscribed' ? 'You have been unsubscribed.' : undefined;
});

function unsubscribe() {
    if (!props.token) return;
    form.post('/newsletters/unsubscribe/' + encodeURIComponent(props.token), {
        headers: { 'X-CSRF-TOKEN': props.csrfToken },
    });
}
</script>
<template>
    <Head title="Unsubscribe" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">Unsubscribe from this newsletter</h1>
        <output v-if="feedback">{{ feedback }}</output>
        <p v-else-if="expired">
            This link has expired. Contact the newsletter owner to stop receiving this newsletter.
        </p>
        <p v-else-if="!token">
            This confirmation is no longer available. Open the link in your email again, or contact the newsletter
            owner.
        </p>
        <template v-else>
            <p>Confirm that you no longer want to receive this newsletter.</p>
            <p v-if="form.hasErrors" role="alert">
                The link could not be used. Open the link in your email again, or contact the newsletter owner.
            </p>
            <form @submit.prevent="unsubscribe">
                <Button :disabled="form.processing" class="w-fit" type="submit">Unsubscribe</Button>
            </form>
        </template>
    </main>
</template>
