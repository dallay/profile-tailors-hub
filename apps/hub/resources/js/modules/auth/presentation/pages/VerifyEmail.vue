<script lang="ts" setup>
import { Form } from '@inertiajs/vue3';
import AuthCard from '@/modules/auth/presentation/components/AuthCard.vue';
import { Button } from '@/components/ui/button';
import { useI18n } from 'vue-i18n';

const { t } = useI18n();

defineProps<{ status?: string }>();
</script>

<template>
    <AuthCard :title="t('auth.verify.title')" :description="t('auth.verify.description')" :status="status">
        <div class="grid gap-3">
            <Form
                action="/email/verification-notification"
                method="post"
                v-slot="{ errors, processing }"
                class="grid gap-2"
            >
                <p v-if="errors.email" role="alert" class="text-sm text-destructive">{{ errors.email }}</p>
                <Button type="submit" class="w-full" :disabled="processing">{{ t('auth.verify.resend') }}</Button>
            </Form>
            <Form action="/logout" method="post" v-slot="{ processing }">
                <Button type="submit" class="w-full" variant="outline" :disabled="processing">{{
                    t('auth.signOut')
                }}</Button>
            </Form>
        </div>
    </AuthCard>
</template>
