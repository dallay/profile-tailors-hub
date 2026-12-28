<script lang="ts" setup>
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
        :description="
            t(
                'Set up your account to start using your workspace.',
                'Configura tu cuenta para empezar a usar tu espacio de trabajo.',
            )
        "
        :status="status"
        :title="
            authenticated
                ? t('Workspace invitation', 'Invitación al espacio')
                : t('Create an account', 'Crear una cuenta')
        "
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
                <p v-if="joinError" class="text-sm text-brand-destructive-text" role="alert">{{ joinError }}</p>
                <Button :disabled="joining" @click="acceptInvite"
                    >{{ t('Accept invitation', 'Aceptar invitación') }}
                </Button>
            </template>
            <p v-else-if="inviteToken" class="text-sm text-muted-foreground">
                <Link class="underline" href="/verify-email">{{ t('Verify your email', 'Verifica tu correo') }} </Link>
                {{ t(', then reopen this invitation.', ', luego vuelve a abrir esta invitación.') }}
            </p>
            <Link v-else class="text-sm underline" href="/workspaces"
                >{{ t('Back to workspaces', 'Volver a los espacios') }}
            </Link>
        </div>
        <Form
            v-else-if="initialized && (registrationOpen || inviteToken)"
            v-slot="{ errors, processing }"
            :reset-on-error="['password', 'password_confirmation']"
            action="/register"
            class="grid gap-4"
            method="post"
        >
            <input v-if="inviteToken" :value="inviteToken" name="invite_token" type="hidden" />
            <AuthField :error="errors.name" :label="t('Name', 'Nombre')" autofill="name" name="name" type="text" />
            <AuthField
                :error="errors.email"
                :label="t('Email', 'Correo electrónico')"
                :readonly="Boolean(inviteEmail)"
                :value="inviteEmail"
                autofill="email"
                name="email"
                type="email"
            />
            <AuthField
                :error="errors.password"
                :label="t('Password', 'Contraseña')"
                autofill="new-password"
                name="password"
                type="password"
            />
            <AuthField
                :error="errors.password_confirmation"
                :label="t('Confirm password', 'Confirmar contraseña')"
                autofill="new-password"
                name="password_confirmation"
                type="password"
            />
            <p v-if="errors.form" class="text-sm text-brand-destructive-text" role="alert">{{ errors.form }}</p>
            <Button :disabled="processing" class="w-full" type="submit"
                >{{ processing ? t('Please wait…', 'Espera…') : t('Create an account', 'Crear una cuenta') }}
            </Button>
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
            <Link class="font-medium text-foreground underline underline-offset-4" href="/login"
                >{{ t('Sign in', 'Iniciar sesión') }}
            </Link>
            <span v-if="inviteToken">{{
                t(', then reopen this invitation.', ', luego vuelve a abrir esta invitación.')
            }}</span>
        </p>
    </AuthCard>
</template>
