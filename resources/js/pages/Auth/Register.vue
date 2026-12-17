<script setup lang="ts">
import { Form, Link, router } from '@inertiajs/vue3';
import { onMounted, ref } from 'vue';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthField from '@/components/auth/AuthField.vue';
import { message, post } from '@/lib/workspace-requests';
import { Button } from '@/components/ui/button';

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
        :title="authenticated ? 'Workspace invitation' : 'Create an account'"
        description="Set up your account to start using your workspace."
        :status="status"
    >
        <div v-if="authenticated" class="grid gap-3">
            <template v-if="inviteToken && verified">
                <p class="text-sm text-muted-foreground">Accept this invitation with your verified account.</p>
                <p v-if="joinError" role="alert" class="text-sm text-destructive">{{ joinError }}</p>
                <Button :disabled="joining" @click="acceptInvite">Accept invitation</Button>
            </template>
            <p v-else-if="inviteToken" class="text-sm text-muted-foreground">
                <Link href="/verify-email" class="underline">Verify your email</Link>, then reopen this invitation.
            </p>
            <Link v-else href="/workspaces" class="text-sm underline">Back to workspaces</Link>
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
            <AuthField name="name" label="Name" type="text" autofill="name" :error="errors.name" />
            <AuthField
                name="email"
                label="Email"
                type="email"
                autofill="email"
                :error="errors.email"
                :value="inviteEmail"
                :readonly="Boolean(inviteEmail)"
            />
            <AuthField
                name="password"
                label="Password"
                type="password"
                autofill="new-password"
                :error="errors.password"
            />
            <AuthField
                name="password_confirmation"
                label="Confirm password"
                type="password"
                autofill="new-password"
                :error="errors.password_confirmation"
            />
            <p v-if="errors.form" role="alert" class="text-sm text-destructive">{{ errors.form }}</p>
            <Button type="submit" class="w-full" :disabled="processing">{{
                processing ? 'Please wait…' : 'Create an account'
            }}</Button>
        </Form>
        <p v-else-if="initialized" class="text-sm text-muted-foreground">
            Registration is by invitation. Open your invitation link to create an account.
        </p>
        <p v-if="!authenticated" class="mt-4 text-center text-sm text-muted-foreground">
            Already have an account?
            <Link href="/login" class="font-medium text-foreground underline underline-offset-4">Sign in</Link>
            <span v-if="inviteToken">, then reopen this invitation.</span>
        </p>
    </AuthCard>
</template>
