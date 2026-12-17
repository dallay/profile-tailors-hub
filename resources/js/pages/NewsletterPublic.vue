<script setup lang="ts">
import { ref } from 'vue';
import { Head } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { post } from '@/lib/workspace-requests';
const props = defineProps<{ mode: 'subscribe' | 'confirm'; value: string; csrfToken: string }>();
const email = ref(''),
    consent = ref(false),
    busy = ref(false),
    done = ref(false),
    error = ref(false);
async function submit() {
    if (busy.value) return;
    busy.value = true;
    error.value = false;
    try {
        await post(
            '/newsletters/' + props.mode + '/' + encodeURIComponent(props.value),
            props.mode === 'subscribe' ? { email: email.value, consent: consent.value } : {},
            props.csrfToken,
        );
        done.value = true;
    } catch {
        error.value = true;
    } finally {
        busy.value = false;
    }
}
</script>
<template>
    <Head :title="mode === 'subscribe' ? 'Subscribe' : 'Confirm subscription'" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">
            {{ mode === 'subscribe' ? 'Subscribe to the newsletter' : 'Confirm subscription' }}
        </h1>
        <p v-if="done" role="status">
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
                        v-model="email"
                        type="email"
                        required
                        maxlength="254"
                        class="rounded-md border bg-background p-2"
                /></label>
                <label class="flex gap-2"
                    ><input v-model="consent" type="checkbox" required />I agree to receive this newsletter.</label
                >
            </template>
            <p v-else>Confirm that you want to receive this newsletter.</p>
            <p v-if="error" role="alert">The request could not be completed. Please try again.</p>
            <Button class="w-fit" :disabled="busy" type="submit">{{
                mode === 'subscribe' ? 'Subscribe' : 'Confirm'
            }}</Button>
        </form>
    </main>
</template>
