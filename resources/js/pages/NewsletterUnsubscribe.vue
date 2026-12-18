<script setup lang="ts">
import { Head, useForm, usePage } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
const props = defineProps<{ token: string; csrfToken: string }>();
const page = usePage();
const form = useForm({});
function unsubscribe() {
    form.post('/newsletters/unsubscribe/' + encodeURIComponent(props.token), {
        headers: { 'X-CSRF-TOKEN': props.csrfToken },
    });
}
</script>
<template>
    <Head title="Unsubscribe" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">Unsubscribe from this newsletter</h1>
        <p v-if="page.flash.newsletter === 'unsubscribed'" role="status">You have been unsubscribed.</p>
        <template v-else>
            <p>Confirm that you no longer want to receive this newsletter.</p>
            <p v-if="form.hasErrors" role="alert">The link could not be used. Contact the newsletter owner for help.</p>
            <Button class="w-fit" :disabled="form.processing" @click="unsubscribe">Unsubscribe</Button>
        </template>
    </main>
</template>
