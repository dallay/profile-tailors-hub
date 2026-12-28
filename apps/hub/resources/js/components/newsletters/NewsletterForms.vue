<script lang="ts" setup>
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const { publicFormUrl } = useNewsletterWorkspace();
</script>

<template>
    <article class="max-w-2xl">
        <Card>
            <CardHeader>
                <CardTitle>{{ t('Public signup form', 'Formulario público de suscripción') }}</CardTitle>
                <CardDescription
                    >{{
                        t(
                            'This hosted form belongs to the active publication and requires consent and email confirmation.',
                            'Este formulario alojado pertenece a la publicación activa y requiere consentimiento y confirmación por correo.',
                        )
                    }}
                </CardDescription>
            </CardHeader>
            <CardContent>
                <p class="mb-3 break-all text-sm text-muted-foreground">{{ publicFormUrl }}</p>
                <Button as-child variant="outline">
                    <Link :href="publicFormUrl" rel="noopener noreferrer" target="_blank"
                        >{{ t('Open public form', 'Abrir formulario público') }}
                    </Link>
                </Button>
            </CardContent>
        </Card>
    </article>
</template>
