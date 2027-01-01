<script lang="ts" setup>
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/modules/auth/presentation/components/AuthCard.vue';
import AuthField from '@/modules/auth/presentation/components/AuthField.vue';
import { Button } from '@/components/ui/button';
import { useI18n } from 'vue-i18n';

const { t } = useI18n();

defineProps<{ status?: string }>();
</script>
<template>
    <AuthCard :title="t('auth.forgot.title')" :description="t('auth.forgot.description')" :status="status">
        <Form action="/forgot-password" method="post" v-slot="{ errors, processing }" class="grid gap-4">
            <AuthField name="email" :label="t('auth.email')" type="email" autofill="email" :error="errors.email" />
            <Button type="submit" class="w-full" :disabled="processing">{{ t('auth.forgot.send') }}</Button>
            <Link href="/login" class="text-sm font-medium underline underline-offset-4">{{
                t('auth.backToSignIn')
            }}</Link>
        </Form>
    </AuthCard>
</template>
