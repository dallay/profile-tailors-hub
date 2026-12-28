<script lang="ts" setup>
import { computed, toRefs } from 'vue';
import { Link } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { t } from '@/lib/locale';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { activePublication } = toRefs(workspace.props);
const publicArchiveUrl = computed(() => `/newsletters/publications/${activePublication.value.id}`);
</script>

<template>
    <article class="max-w-2xl">
        <Card>
            <CardHeader>
                <CardTitle>{{ t('Public archive', 'Archivo público') }}</CardTitle>
                <CardDescription
                    >{{
                        t(
                            'Only Issues with sent deliveries appear in this publication archive.',
                            'El archivo solo muestra ediciones con entregas enviadas.',
                        )
                    }}
                </CardDescription>
            </CardHeader>
            <CardContent class="grid gap-3">
                <Badge :variant="activePublication.publicEnabled ? 'secondary' : 'outline'">
                    {{ activePublication.publicEnabled ? t('Published', 'Publicado') : t('Disabled', 'Desactivado') }}
                </Badge>
                <p class="break-all text-sm text-muted-foreground">{{ publicArchiveUrl }}</p>
                <Button v-if="activePublication.publicEnabled" as-child variant="outline">
                    <Link :href="publicArchiveUrl" rel="noopener noreferrer" target="_blank"
                        >{{ t('Open public archive', 'Abrir archivo público') }}
                    </Link>
                </Button>
            </CardContent>
        </Card>
    </article>
</template>
