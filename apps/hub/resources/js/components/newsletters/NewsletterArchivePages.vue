<script lang="ts" setup>
import { computed, toRefs } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useNewsletterWorkspace } from './workspace';

const workspace = useNewsletterWorkspace();
const { activePublication } = toRefs(workspace.props);
const publicArchiveUrl = computed(() => `/newsletters/publications/${activePublication.value.id}`);
const { t } = useI18n();
</script>

<template>
    <article class="max-w-2xl">
        <Card>
            <CardHeader>
                <CardTitle>{{ t('newsletters.archivePages.title') }}</CardTitle>
                <CardDescription>{{ t('newsletters.archivePages.description') }} </CardDescription>
            </CardHeader>
            <CardContent class="grid gap-3">
                <Badge :variant="activePublication.publicEnabled ? 'secondary' : 'outline'">
                    {{
                        activePublication.publicEnabled
                            ? t('newsletters.archivePages.published')
                            : t('newsletters.archivePages.disabled')
                    }}
                </Badge>
                <p class="break-all text-sm text-muted-foreground">{{ publicArchiveUrl }}</p>
                <Button v-if="activePublication.publicEnabled" as-child variant="outline">
                    <a :href="publicArchiveUrl" rel="noopener noreferrer" target="_blank"
                        >{{ t('newsletters.archivePages.open') }}
                    </a>
                </Button>
            </CardContent>
        </Card>
    </article>
</template>
