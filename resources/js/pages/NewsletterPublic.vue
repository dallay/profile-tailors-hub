<script setup lang="ts">
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
const props = defineProps<{ mode: 'subscribe' | 'confirm'; value: string; csrfToken: string }>();
const page = usePage();
const form = useForm({ email: '', consent: false });
function submit() {
    form.post('/newsletters/' + props.mode + '/' + encodeURIComponent(props.value), {
        headers: { 'X-CSRF-TOKEN': props.csrfToken },
    });
}
</script>
<template>
    <Head :title="mode === 'subscribe' ? 'Subscribe' : 'Confirm subscription'" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{ mode === 'subscribe' ? 'Subscribe to the newsletter' : 'Confirm subscription' }}
        </h1>
        <p v-if="page.flash.newsletter === (mode === 'subscribe' ? 'accepted' : 'confirmed')" role="status">
            {{
                mode === 'subscribe'
                    ? 'If this address can subscribe, a confirmation email will be sent.'
                    : 'Your subscription is confirmed.'
            }}
        </p>
        <form v-else class="grid gap-4" @submit.prevent="submit">
            <template v-if="mode === 'subscribe'">
                <label class="grid gap-1"
                    >Email<input
                        v-model="form.email"
                        type="email"
                        required
                        maxlength="254"
                        class="rounded-md border bg-background p-2"
                /></label>
                <label class="flex gap-2"
                    ><input v-model="form.consent" type="checkbox" required />I agree to receive this newsletter.</label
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
