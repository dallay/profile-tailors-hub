<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useNewsletterWorkspace } from './workspace';

const { publicFormUrl } = useNewsletterWorkspace();
const { t } = useI18n();
</script>

<template>
    <article class="max-w-2xl">
        <Card>
            <CardHeader>
                <CardTitle>{{ t('newsletters.forms.title') }}</CardTitle>
                <CardDescription>{{ t('newsletters.forms.description') }} </CardDescription>
            </CardHeader>
            <CardContent>
                <p class="mb-3 break-all text-sm text-muted-foreground">{{ publicFormUrl }}</p>
                <Button as-child variant="outline">
                    <a :href="publicFormUrl" rel="noopener noreferrer" target="_blank"
                        >{{ t('newsletters.forms.open') }}
                    </a>
                </Button>
            </CardContent>
        </Card>
    </article>
</template>
