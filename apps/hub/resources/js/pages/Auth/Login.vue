<script lang="ts" setup>
import { Form, Head, Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldSeparator } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { escapeHeadText } from '@/lib/head-text';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';

const props = defineProps<{ registrationOpen?: boolean; socialProviders?: string[]; status?: string }>();
const page = usePage();
const notice = computed(() => (typeof page.flash?.status === 'string' ? page.flash.status : props.status));

const providerNames: Record<string, string> = {
    google: 'Google',
    linkedin: 'LinkedIn',
    github: 'GitHub',
    microsoft: 'Microsoft',
};
const providers = computed(() => (props.socialProviders ?? []).filter((name) => name in providerNames));
</script>

<template>
    <Head>
        <title>{{ escapeHeadText(t('Sign in', 'Iniciar sesión')) }}</title>
    </Head>
    <main class="flex min-h-svh flex-col items-center justify-center bg-muted p-4 sm:p-6 md:p-10">
        <div class="flex w-full max-w-sm flex-col gap-6 md:max-w-4xl">
            <Card class="overflow-hidden p-0">
                <CardContent class="grid p-0 md:grid-cols-2">
                    <Form
                        action="/login"
                        method="post"
                        :reset-on-error="['password']"
                        v-slot="{ errors, processing }"
                        class="p-6 md:p-8"
                    >
                        <FieldGroup>
                            <div class="flex flex-col items-center gap-2 text-center">
                                <img :src="'/brand/isotype.svg'" alt="" height="32" width="32" class="md:hidden" />
                                <h1 class="text-2xl font-bold">{{ t('Sign in', 'Iniciar sesión') }}</h1>
                                <p class="text-balance text-muted-foreground">
                                    {{
                                        t(
                                            'Welcome back to your Profile Tailors account',
                                            'Hola de nuevo, entra en tu cuenta de Profile Tailors',
                                        )
                                    }}
                                </p>
                            </div>
                            <Alert v-if="notice">
                                <AlertDescription>{{ notice }}</AlertDescription>
                            </Alert>
                            <Field :data-invalid="errors.email ? true : undefined">
                                <label class="text-sm leading-snug font-medium" for="email">{{
                                    t('Email', 'Correo electrónico')
                                }}</label>
                                <Input
                                    id="email"
                                    name="email"
                                    type="email"
                                    autocomplete="email"
                                    placeholder="tu@empresa.com"
                                    :aria-invalid="errors.email ? true : undefined"
                                    required
                                />
                                <FieldError v-if="errors.email">{{ errors.email }}</FieldError>
                            </Field>
                            <Field :data-invalid="errors.password ? true : undefined">
                                <div class="flex items-center">
                                    <label class="text-sm leading-snug font-medium" for="password">{{
                                        t('Password', 'Contraseña')
                                    }}</label>
                                    <Link
                                        href="/forgot-password"
                                        class="ml-auto text-sm underline-offset-4 hover:underline"
                                    >
                                        {{ t('Forgot your password?', '¿Olvidaste tu contraseña?') }}
                                    </Link>
                                </div>
                                <Input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autocomplete="current-password"
                                    :aria-invalid="errors.password ? true : undefined"
                                    required
                                />
                                <FieldError v-if="errors.password">{{ errors.password }}</FieldError>
                            </Field>
                            <FieldError v-if="errors.form">{{ errors.form }}</FieldError>
                            <Field>
                                <Button type="submit" :disabled="processing">
                                    <Spinner v-if="processing" data-icon="inline-start" />
                                    {{ t('Sign in', 'Iniciar sesión') }}
                                </Button>
                            </Field>
                            <template v-if="providers.length">
                                <FieldSeparator class="*:data-[slot=field-separator-content]:bg-card">
                                    {{ t('Or continue with', 'O continúa con') }}
                                </FieldSeparator>
                                <Field class="flex-row gap-3">
                                    <Button
                                        v-for="provider in providers"
                                        :key="provider"
                                        variant="outline"
                                        class="flex-1"
                                        as-child
                                    >
                                        <a
                                            :href="`/auth/${provider}/redirect`"
                                            :title="
                                                t(
                                                    `Continue with ${providerNames[provider]}`,
                                                    `Continuar con ${providerNames[provider]}`,
                                                )
                                            "
                                        >
                                            <SocialProviderIcon :provider="provider" />
                                            <span :class="cn(providers.length > 2 && 'sr-only')">{{
                                                t(
                                                    `Continue with ${providerNames[provider]}`,
                                                    `Continuar con ${providerNames[provider]}`,
                                                )
                                            }}</span>
                                        </a>
                                    </Button>
                                </Field>
                                <FieldDescription class="text-center">
                                    {{
                                        t(
                                            'Only for existing accounts with the same email.',
                                            'Solo para cuentas existentes con el mismo correo.',
                                        )
                                    }}
                                </FieldDescription>
                            </template>
                            <FieldDescription v-if="registrationOpen" class="text-center">
                                {{ t("Don't have an account?", '¿No tienes cuenta?') }}
                                <Link href="/register">{{ t('Sign up', 'Regístrate') }}</Link>
                            </FieldDescription>
                        </FieldGroup>
                    </Form>
                    <div class="relative hidden flex-col justify-between overflow-hidden bg-muted p-8 md:flex">
                        <div class="flex items-center gap-2 font-semibold">
                            <img :src="'/brand/isotype.svg'" alt="" height="28" width="28" />
                            <span>Profile Tailors</span>
                        </div>
                        <img
                            :src="'/brand/stitch-flow-light.svg'"
                            alt=""
                            class="-mx-8 w-[calc(100%+4rem)] max-w-none dark:hidden"
                        />
                        <img
                            :src="'/brand/stitch-flow-dark.svg'"
                            alt=""
                            class="-mx-8 hidden w-[calc(100%+4rem)] max-w-none dark:block"
                        />
                        <p class="max-w-xs text-balance text-lg font-medium">
                            {{
                                t(
                                    'Social posts, links and newsletters, stitched into one workspace.',
                                    'Publicaciones, enlaces y newsletters, cosidos en un solo espacio.',
                                )
                            }}
                        </p>
                    </div>
                </CardContent>
            </Card>
        </div>
    </main>
</template>
