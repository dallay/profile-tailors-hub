<script setup lang="ts">
import { computed } from 'vue';
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { readNewsletterFlash } from '@/lib/newsletter-flash';
const props = defineProps<{ mode: 'subscribe' | 'confirm'; value: string; csrfToken: string }>();
const page = usePage();
const form = useForm({ email: '', consent: false });
const feedback = computed(() => {
    const flash = readNewsletterFlash(page.flash.newsletter);
    if (flash?.code === 'subscription_requested')
        return 'If this address can subscribe, a confirmation email will be sent.';
    if (flash?.code === 'subscription_confirmed') return 'Your subscription is confirmed.';
    return undefined;
});

function submit() {
    form.post('/newsletters/' + props.mode + '/' + encodeURIComponent(props.value), {
        headers: { 'X-CSRF-TOKEN': props.csrfToken },
        onSuccess: () => form.reset(),
    });
}
</script>
<template>
    <Head :title="mode === 'subscribe' ? 'Subscribe' : 'Confirm subscription'" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{ mode === 'subscribe' ? 'Subscribe to the newsletter' : 'Confirm subscription' }}
        </h1>
        <p v-if="feedback" role="status">{{ feedback }}</p>
        <form v-else class="grid gap-4" @submit.prevent="submit">
            <template v-if="mode === 'subscribe'">
                <label class="grid gap-1"
                    >Email<input
                        v-model="form.email"
                        type="email"
                        required
                        maxlength="254"
                        :disabled="form.processing"
                        class="rounded-md border bg-background p-2"
                /></label>
                <p v-if="form.errors.email" role="alert" class="text-sm text-destructive">{{ form.errors.email }}</p>
                <label class="flex gap-2"
                    ><input v-model="form.consent" type="checkbox" required :disabled="form.processing" />I agree to
                    receive this newsletter.</label
                >
            </template>
            <p v-else>Confirm that you want to receive this newsletter.</p>
            <p v-if="form.hasErrors" role="alert">{{ Object.values(form.errors)[0] }}</p>
            <Button class="w-fit" :disabled="form.processing" type="submit">{{
                mode === 'subscribe' ? 'Subscribe' : 'Confirm'
            }}</Button>
        </form>
    </main>
</template>
