<script setup lang="ts">
import { ref } from 'vue';
import { Head } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { post } from '@/lib/workspace-requests';
const props = defineProps<{ token: string; csrfToken: string }>();
const busy = ref(false),
    done = ref(false),
    error = ref(false);
async function unsubscribe() {
    if (busy.value) return;
    busy.value = true;
    error.value = false;
    try {
        await post('/newsletters/unsubscribe/' + encodeURIComponent(props.token), {}, props.csrfToken);
        done.value = true;
    } catch {
        error.value = true;
    } finally {
        busy.value = false;
    }
}
</script>
<template>
    <Head title="Unsubscribe" />
    <main class="mx-auto flex min-h-screen max-w-lg flex-col justify-center gap-4 p-6">
        <h1 class="text-2xl font-semibold">Unsubscribe from this newsletter</h1>
        <p v-if="done" role="status">You have been unsubscribed.</p>
        <template v-else>
            <p>Confirm that you no longer want to receive this newsletter.</p>
            <p v-if="error" role="alert">The link could not be used. Contact the newsletter owner for help.</p>
            <Button class="w-fit" :disabled="busy" @click="unsubscribe">Unsubscribe</Button>
        </template>
    </main>
</template>
