<script lang="ts" setup>
import { Form, Link } from '@inertiajs/vue3';
import AuthCard from '@/modules/auth/presentation/components/AuthCard.vue';
import AuthField from '@/modules/auth/presentation/components/AuthField.vue';
import { Button } from '@/components/ui/button';
import { useI18n } from 'vue-i18n';

const { t } = useI18n();

defineProps<{ email: string; token: string; status?: string }>();
</script>
<template>
    <AuthCard :title="t('auth.reset.title')" :description="t('auth.reset.description')" :status="status">
        <Form
            action="/reset-password"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            v-slot="{ errors, processing }"
            class="grid gap-4"
        >
            <input type="hidden" name="token" :value="token" />
            <AuthField
                name="email"
                :label="t('auth.email')"
                type="email"
                autofill="email"
                :value="email"
                :error="errors.email"
            />
            <AuthField
                name="password"
                :label="t('auth.reset.newPassword')"
                type="password"
                autofill="new-password"
                :error="errors.password"
            />
            <AuthField
                name="password_confirmation"
                :label="t('auth.reset.confirmNewPassword')"
                type="password"
                autofill="new-password"
                :error="errors.password_confirmation"
            />
            <p v-if="errors.token || errors.form" role="alert" class="text-sm text-destructive">
                {{ errors.token || errors.form }}
            </p>
            <Button type="submit" class="w-full" :disabled="processing">{{ t('auth.reset.save') }}</Button>
            <Link href="/login" class="text-sm font-medium underline underline-offset-4">{{
                t('auth.backToSignIn')
            }}</Link>
        </Form>
    </AuthCard>
</template>
