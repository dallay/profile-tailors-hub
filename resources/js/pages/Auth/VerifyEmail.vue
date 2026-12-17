<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import AuthCard from '@/components/auth/AuthCard.vue';
import { Button } from '@/components/ui/button';

defineProps<{ status?: string }>();
</script>

<template>
    <AuthCard
        title="Verify your email"
        description="Follow the link in your inbox to verify your email address and continue."
        :status="status"
    >
        <div class="grid gap-3">
            <Form
                action="/email/verification-notification"
                method="post"
                v-slot="{ errors, processing }"
                class="grid gap-2"
            >
                <p v-if="errors.email" role="alert" class="text-sm text-destructive">{{ errors.email }}</p>
                <Button type="submit" class="w-full" :disabled="processing">Resend verification email</Button>
            </Form>
            <Form action="/logout" method="post" v-slot="{ processing }">
                <Button type="submit" class="w-full" variant="outline" :disabled="processing">Sign out</Button>
            </Form>
        </div>
    </AuthCard>
</template>
