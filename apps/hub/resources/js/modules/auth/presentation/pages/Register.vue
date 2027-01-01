<script lang="ts" setup>
import { Form, Link, router } from '@inertiajs/vue3';
import { onMounted, ref } from 'vue';
import AuthCard from '@/modules/auth/presentation/components/AuthCard.vue';
import AuthField from '@/modules/auth/presentation/components/AuthField.vue';
import { message, post } from '@/lib/workspace-requests';
import { Button } from '@/components/ui/button';
import { useI18n } from 'vue-i18n';

const { t } = useI18n();

const props = defineProps<{
    registrationOpen?: boolean;
    inviteEmail?: string;
    status?: string;
    authenticated?: boolean;
    verified?: boolean;
    csrfToken?: string;
}>();

const inviteToken = ref('');
const initialized = ref(false);
const joining = ref(false);
const joinError = ref('');

async function acceptInvite() {
    if (joining.value || !props.csrfToken || !inviteToken.value) return;
    joining.value = true;
    joinError.value = '';
    try {
        const result = await post('/workspaces/invitations/accept', { token: inviteToken.value }, props.csrfToken);
        router.visit(result.next ?? '/workspaces');
    } catch (error) {
        joinError.value = message(error);
    } finally {
        joining.value = false;
    }
}

onMounted(() => {
    inviteToken.value = new URLSearchParams(window.location.hash.slice(1)).get('invite') ?? '';
    initialized.value = true;
});
</script>

<template>
    <AuthCard
        :title="authenticated ? t('auth.register.invitationTitle') : t('auth.register.title')"
        :description="t('auth.register.description')"
        :status="status"
    >
        <div v-if="authenticated" class="grid gap-3">
            <template v-if="inviteToken && verified">
                <p class="text-sm text-muted-foreground">
                    {{ t('auth.register.acceptWithVerified') }}
                </p>
                <p v-if="joinError" role="alert" class="text-sm text-destructive">{{ joinError }}</p>
                <Button :disabled="joining" @click="acceptInvite">{{ t('auth.register.acceptInvitation') }}</Button>
            </template>
            <p v-else-if="inviteToken" class="text-sm text-muted-foreground">
                <Link href="/verify-email" class="underline">{{ t('auth.register.verifyEmailLink') }}</Link
                >{{ t('auth.register.thenReopen') }}
            </p>
            <Link v-else href="/workspaces" class="text-sm underline">{{ t('auth.register.backToWorkspaces') }}</Link>
        </div>
        <Form
            v-else-if="initialized && (registrationOpen || inviteToken)"
            action="/register"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            v-slot="{ errors, processing }"
            class="grid gap-4"
        >
            <input v-if="inviteToken" type="hidden" name="invite_token" :value="inviteToken" />
            <AuthField name="name" :label="t('auth.register.name')" type="text" autofill="name" :error="errors.name" />
            <AuthField
                name="email"
                :label="t('auth.email')"
                type="email"
                autofill="email"
                :error="errors.email"
                :value="inviteEmail"
                :readonly="Boolean(inviteEmail)"
            />
            <AuthField
                name="password"
                :label="t('auth.password')"
                type="password"
                autofill="new-password"
                :error="errors.password"
            />
            <AuthField
                name="password_confirmation"
                :label="t('auth.register.confirmPassword')"
                type="password"
                autofill="new-password"
                :error="errors.password_confirmation"
            />
            <p v-if="errors.form" role="alert" class="text-sm text-destructive">{{ errors.form }}</p>
            <Button type="submit" class="w-full" :disabled="processing">{{
                processing ? t('auth.register.pleaseWait') : t('auth.register.title')
            }}</Button>
        </Form>
        <p v-else-if="initialized" class="text-sm text-muted-foreground">
            {{ t('auth.register.invitationOnly') }}
        </p>
        <p v-if="!authenticated" class="mt-4 text-center text-sm text-muted-foreground">
            {{ t('auth.register.haveAccount') }}
            <Link href="/login" class="font-medium text-foreground underline underline-offset-4">{{
                t('auth.signIn')
            }}</Link>
            <span v-if="inviteToken">{{ t('auth.register.thenReopen') }}</span>
        </p>
    </AuthCard>
</template>
