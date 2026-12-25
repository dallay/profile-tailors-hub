<script setup lang="ts">
import { Form, Link, router } from '@inertiajs/vue3';
import { onMounted, ref } from 'vue';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { message, post } from '@/lib/workspace-requests';
import { Button } from '@/components/ui/button';
import { t } from '@/lib/locale';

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
        :title="
            authenticated
                ? t('Workspace invitation', 'Invitación al espacio')
                : t('Create an account', 'Crear una cuenta')
        "
        :description="
            t(
                'Set up your account to start using your workspace.',
                'Configura tu cuenta para empezar a usar tu espacio de trabajo.',
            )
        "
        :status="status"
    >
        <div v-if="authenticated" class="grid gap-3">
            <template v-if="inviteToken && verified">
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Accept this invitation with your verified account.',
                            'Acepta esta invitación con tu cuenta verificada.',
                        )
                    }}
                </p>
                <p v-if="joinError" role="alert" class="text-sm text-brand-destructive-text">{{ joinError }}</p>
                <Button :disabled="joining" @click="acceptInvite">{{
                    t('Accept invitation', 'Aceptar invitación')
                }}</Button>
            </template>
            <p v-else-if="inviteToken" class="text-sm text-muted-foreground">
                <Link href="/verify-email" class="underline">{{ t('Verify your email', 'Verifica tu correo') }}</Link
                >{{ t(', then reopen this invitation.', ', luego vuelve a abrir esta invitación.') }}
            </p>
            <Link v-else href="/workspaces" class="text-sm underline">{{
                t('Back to workspaces', 'Volver a los espacios')
            }}</Link>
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
            <AuthField name="name" :label="t('Name', 'Nombre')" type="text" autofill="name" :error="errors.name" />
            <AuthField
                name="email"
                :label="t('Email', 'Correo electrónico')"
                type="email"
                autofill="email"
                :error="errors.email"
                :value="inviteEmail"
                :readonly="Boolean(inviteEmail)"
            />
            <AuthField
                name="password"
                :label="t('Password', 'Contraseña')"
                type="password"
                autofill="new-password"
                :error="errors.password"
            />
            <AuthField
                name="password_confirmation"
                :label="t('Confirm password', 'Confirmar contraseña')"
                type="password"
                autofill="new-password"
                :error="errors.password_confirmation"
            />
            <p v-if="errors.form" role="alert" class="text-sm text-brand-destructive-text">{{ errors.form }}</p>
            <Button type="submit" class="w-full" :disabled="processing">{{
                processing ? t('Please wait…', 'Espera…') : t('Create an account', 'Crear una cuenta')
            }}</Button>
        </Form>
        <p v-else-if="initialized" class="text-sm text-muted-foreground">
            {{
                t(
                    'Registration is by invitation. Open your invitation link to create an account.',
                    'El registro requiere una invitación. Abre el enlace que recibiste para crear una cuenta.',
                )
            }}
        </p>
        <p v-if="!authenticated" class="mt-4 text-center text-sm text-muted-foreground">
            {{ t('Already have an account?', '¿Ya tienes una cuenta?') }}
            <Link href="/login" class="font-medium text-foreground underline underline-offset-4">{{
                t('Sign in', 'Iniciar sesión')
            }}</Link>
            <span v-if="inviteToken">{{
                t(', then reopen this invitation.', ', luego vuelve a abrir esta invitación.')
            }}</span>
        </p>
    </AuthCard>
</template>
